//! Decoded records composed of compact records and their optional values.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::depth::Depth;
use metadata::registry::{TypeDef, TypeId};

use crate::header::layout::{FieldType, Struct};
use crate::rust::decode::optional;
use crate::rust::decode::record::{
    self, ItemPath, Layouts, Model, Package, Records, Reference, RenderError, Root, Source, Target,
    TypeNames, cast, export, growth, naming, operation,
};
use crate::rust::source::Module;
use crate::rust::{self, package, storage};

/// One admitted nested record result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Output {
    /// The type of the constant.
    form: Form,
    /// Its Rust module.
    module: Vec<String>,
    /// Its source name.
    source: String,
    /// Its frozen C export.
    export: String,
    /// The native constant literal, when the metadata embeds the result.
    literal: Option<Source>,
}

impl Output {
    /// Returns whether the operation accepts an encoded value.
    pub(crate) const fn reads_input(&self) -> bool {
        self.literal.is_none()
    }

    /// Returns the C export function name.
    pub(crate) fn export(&self) -> &str {
        &self.export
    }

    /// Names an item emitted in this operation's native module.
    fn operation(&self, name: &str) -> Reference {
        let mut path = self.module.clone();
        path.push(String::from(name));
        Reference { root: Root::Interface, path }
    }
}

/// A compact record, its optional value or the product of such admitted fields.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Form {
    /// An existing compact record.
    Compact(TypeId),
    /// An option with a compact-record payload and a one-arm C union.
    Optional { payload: TypeId, foreign: ItemPath },
    /// A composite whose fields have a common C alignment.
    Product(Box<Product>),
}

/// An admitted composite in both Rust packages.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Product {
    native: ItemPath,
    foreign: ItemPath,
    fields: Vec<(String, Form)>,
}

/// The Rust value or the frozen layout published to C.
#[derive(Clone, Copy)]
enum Representation {
    Native,
    Foreign,
}

/// The metadata and the corresponding target declarations.
struct Lowering<'model, 'metadata, 'header> {
    model: &'model Model<'metadata>,
    target: &'model Target<'header>,
    layouts: &'model Layouts,
    names: &'model TypeNames,
}

pub(crate) fn lower(
    records: &mut Records,
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &Layouts,
    names: &TypeNames,
) -> Result<(), RenderError> {
    let lowering = Lowering { model, target, layouts, names };
    // reason: the target names one operation per metadata operation in the same order.
    for (operation, declaration) in model.operations.iter().zip(&target.operations) {
        let Some((output, source)) = record::source_input(operation) else { continue };
        let family = if source.is_some() { operation::CONSTANTS } else { storage::STORAGE };
        let Some(decoder) = &declaration.output else { continue };
        if records.outputs.iter().any(|item| item.export == decoder.function) {
            continue;
        }
        let Some(view) = lowering.view(&decoder.ty) else { continue };
        let ty = model.require(output).map_err(RenderError::Model)?;
        if ty.fixed_size.is_some() || !matches!(ty.source.type_def, TypeDef::Composite(_)) {
            continue;
        }
        let Some(form @ Form::Product(_)) = lowering.form(records, output, view, Depth::ROOT)?
        else {
            continue;
        };
        let literal = if let Some(source) = source {
            let mut literal = Source::EMPTY;
            let rest = write_literal(&mut literal, records, &form, source, Depth::ROOT)?;
            if !rest.is_empty() {
                return Err(RenderError::Malformed);
            }
            Some(literal)
        } else {
            let Form::Product(product) = &form else { return Err(RenderError::Malformed) };
            if !product.fields.iter().all(|(_, field)| {
                matches!(field, Form::Compact(id) if records.outputs.iter().any(|admitted|
                    admitted.record == *id && matches!(admitted.input, record::Input::Encoded)))
            }) {
                continue;
            }
            None
        };
        let constant = Output {
            form,
            module: operation::module_path(family, operation)?,
            source: operation::source(operation),
            export: decoder.function.clone(),
            literal,
        };
        growth::push(&mut records.nested, constant, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    Ok(())
}

impl Lowering<'_, '_, '_> {
    fn view(&self, name: &str) -> Option<&Struct> {
        self.target.view_types.iter().find(|item| item.name == name)
    }

    fn form(
        &self,
        records: &mut Records,
        id: TypeId,
        view: &Struct,
        depth: Depth,
    ) -> Result<Option<Form>, RenderError> {
        let ty = self.model.require(id).map_err(RenderError::Model)?;
        if !ty.inhabited || ty.recursive || view.type_id != Some(self.model.canonical_id(id)) {
            return Ok(None);
        }
        if self.compact(records, id, &view.name)? {
            return Ok(Some(Form::Compact(id)));
        }
        let lower = depth.descend().map_err(rust::too_deep)?;
        if let Some(payload) = optional::payload(self.model, id)? {
            let Some(FieldType::Named(name)) =
                optional::c_payload(&self.target.view_types, &view.name)
            else {
                return Ok(None);
            };
            if !self.compact(records, payload, name)? {
                return Ok(None);
            }
            return Ok(Some(Form::Optional { payload, foreign: self.foreign(view)? }));
        }
        let TypeDef::Composite(members) = ty.source.type_def else { return Ok(None) };
        if members.is_empty() || cast::widen_u32_to_usize(members.len()) != view.fields.len() {
            return Ok(None);
        }
        let mut fields = Vec::new();
        let mut seen = BTreeSet::new();
        // reason: the views have the same count of fields in metadata order.
        for (meta, field) in members.iter().zip(&view.fields) {
            let meta = meta.map_err(|_fault| RenderError::Malformed)?;
            let Some(name) = meta.name else { return Ok(None) };
            let FieldType::Named(child) = &field.ty else { return Ok(None) };
            if crate::names::c_field_identifier(name).map_err(RenderError::Name)? != field.name
                || field.array_len.is_some()
            {
                return Ok(None);
            }
            let rust_name = naming::field_name(name)?;
            if !seen.insert(rust_name.clone()) {
                return Err(RenderError::ImportCollision);
            }
            let Some(child) = self.view(child) else { return Ok(None) };
            let Some(form) = self.form(records, meta.ty, child, lower)? else { return Ok(None) };
            growth::push(&mut fields, (rust_name, form), rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
        }
        let foreign = self.foreign(view)?;
        let native = match self.names.for_id(self.model, id) {
            Some(path) => path.clone(),
            None => foreign.clone(),
        };
        Ok(Some(Form::Product(Box::new(Product { native, foreign, fields }))))
    }

    fn compact(&self, records: &mut Records, id: TypeId, name: &str) -> Result<bool, RenderError> {
        if let Some(compact) = records.values.get(&id) {
            return Ok(compact.c_name == name);
        }
        let Some(record) =
            record::admit_type(self.model, self.target, self.layouts, self.names, id, name)?
        else {
            return Ok(false);
        };
        let _: Option<_> = records.values.insert(id, record);
        Ok(true)
    }

    fn foreign(&self, view: &Struct) -> Result<ItemPath, RenderError> {
        let name = view
            .name
            .strip_prefix(&self.target.runtime_name.type_prefix)
            .ok_or(RenderError::Malformed)?;
        let module = naming::module_name(name.as_bytes())?;
        let native_name = name.strip_suffix("Value").unwrap_or(name);
        Ok(ItemPath {
            module: vec![String::from(record::RESULTS), module],
            name: String::from(native_name),
        })
    }
}

fn write_literal<'input>(
    writer: &mut Source,
    records: &Records,
    form: &Form,
    input: &'input [u8],
    depth: Depth,
) -> Result<&'input [u8], RenderError> {
    match form {
        Form::Compact(id) => write_compact(writer, records, *id, input),
        Form::Optional { payload, foreign: _ } => match input.split_first() {
            Some((&0, rest)) => {
                writer.text("None")?;
                Ok(rest)
            }
            Some((&1, rest)) => {
                writer.text("Some(")?;
                let rest = write_compact(writer, records, *payload, rest)?;
                writer.text(")")?;
                Ok(rest)
            }
            _ => Err(RenderError::Malformed),
        },
        Form::Product(product) => {
            let below = depth.descend().map_err(rust::too_deep)?;
            writer.name(record::reference(&product.native, Root::Local))?;
            writer.text(" { ")?;
            let mut rest = input;
            for (field, member) in &product.fields {
                writer.line(format_args!("{field}: "))?;
                rest = write_literal(writer, records, member, rest, below)?;
                writer.text(", ")?;
            }
            writer.text("}")?;
            Ok(rest)
        }
    }
}

fn write_compact<'input>(
    writer: &mut Source,
    records: &Records,
    id: TypeId,
    input: &'input [u8],
) -> Result<&'input [u8], RenderError> {
    let record = records.values.get(&id).ok_or(RenderError::Malformed)?;
    let (values, rest) = record::read_prefix(input, record.fields.len())?;
    writer.name(record::reference(&record.native, Root::Local))?;
    writer.text(" { ")?;
    // reason: the compact reader returned one value for each field.
    for (field, value) in record.fields.iter().zip(values) {
        let value = rust::constant::grouped(&format!("{value}"));
        writer.line(format_args!("{}: {value}, ", field.name))?;
    }
    writer.text("}")?;
    Ok(rest)
}

pub(crate) fn write_interface(package: &mut Package, records: &Records) -> Result<(), RenderError> {
    for item in &records.nested {
        write_type(package, records, &item.form, Representation::Native, Depth::ROOT)?;
        let module = package.module(&item.module)?;
        module.doc = format!("The decoded result of `{}`.", item.source);
        if let Some(literal) = &item.literal {
            module.items.doc(
                "",
                "///",
                &format!("The admitted metadata value of `{}`.", item.source),
            )?;
            module.items.text("pub const VALUE: ")?;
            type_name(&mut module.items, records, &item.form, Root::Local, Representation::Native)?;
            module.items.text(" = ")?;
            module.items.append(literal)?;
            module.items.text(";\n")?;
        } else {
            write_reader(&mut module.items, records, &item.form, &item.source)?;
        }
    }
    Ok(())
}

/// Reads the products of compact records in their declared order.
fn write_reader(
    writer: &mut Source,
    records: &Records,
    form: &Form,
    source: &str,
) -> Result<(), RenderError> {
    let Form::Product(product) = form else { return Err(RenderError::Malformed) };
    writer.doc("", "///", &format!("Decodes the complete SCALE value of `{source}`."))?;
    writer.text("pub fn decode(input: &[u8]) -> Result<")?;
    writer.name(record::reference(&product.native, Root::Local))?;
    writer.text(", ")?;
    writer.name(record::decode::error(Root::Local))?;
    writer.text("> {\n    ")?;
    writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
    writer.text("(input, |rest| {\n")?;
    for (name, field) in &product.fields {
        let binding = record::decode::local_binding(name);
        writer.line(format_args!("        let ({binding}, rest) = "))?;
        type_name(writer, records, field, Root::Local, Representation::Native)?;
        writer.text("::read(rest)?;\n")?;
    }
    writer.text("        Ok((")?;
    writer.name(record::reference(&product.native, Root::Local))?;
    writer.text(" { ")?;
    for (name, _) in &product.fields {
        let init = record::decode::field_initializer(name);
        writer.line(format_args!("{init}, "))?;
    }
    writer.text("}, rest))\n    })\n}\n")
}

pub(crate) fn write_exports(package: &mut Package, records: &Records) -> Result<(), RenderError> {
    for item in &records.nested {
        write_type(package, records, &item.form, Representation::Foreign, Depth::ROOT)?;
        let module = package.module(&item.module)?;
        module.doc = format!("The C export of `{}`.", item.source);
        let writer = &mut module.items;
        let mut ty = Source::EMPTY;
        type_name(&mut ty, records, &item.form, Root::Local, Representation::Foreign)?;
        let input = if item.reads_input() { "The input is readable for its length. " } else { "" };
        writer.doc("", "///", &format!("Writes the decoded value of `{}`.\n\n# Safety\n\n{input}The non-null destination is writable for one value.", item.source))?;
        writer.line(format_args!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(",
            item.export
        ))?;
        if item.reads_input() {
            writer.text("encoded: ")?;
            writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
            writer.text(", ")?;
        }
        writer.text("output_value: ")?;
        export::write_pointer(writer, &ty)?;
        writer.text(") -> ")?;
        writer.name(export::status())?;
        writer.text(" {\n")?;
        export::write_safety(
            writer,
            &[" the caller guarantees the pointers under the export contract."],
        )?;
        writer.text("    ")?;
        writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
        if item.reads_input() {
            writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
            writer.doc("", "///", "Admits the destination and decodes the record.\n\n# Safety\n\nThe caller lends the input and writable destination.")?;
            writer.text("unsafe fn decode_output(encoded: ")?;
            writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
            writer.text(", output_value: ")?;
        } else {
            writer.text("(unsafe { write_constant(output_value) })\n}\n\n")?;
            writer.doc("", "///", "Admits the destination and writes the constant.\n\n# Safety\n\nThe non-null destination is writable for one value.")?;
            writer.text("unsafe fn write_constant(output_value: ")?;
        }
        export::write_pointer(writer, &ty)?;
        writer.text(") -> Result<(), ")?;
        writer.name(export::status())?;
        writer.text("> {\n")?;
        write_publish(writer, item, &ty)?;
    }
    Ok(())
}

/// Publishes the complete decoded value after admitting the C arguments.
fn write_publish(writer: &mut Source, output: &Output, ty: &Source) -> Result<(), RenderError> {
    if output.reads_input() {
        export::write_safety(
            writer,
            &[" the caller lends the input and the writable destination."],
        )?;
        writer.text("    unsafe { ")?;
        writer
            .name(Reference::new(Root::Local, &[record::decode::export::DECODE, "read_layout"]))?;
        writer.text("(encoded, output_value, |input| ")?;
        writer.name(output.operation("decode"))?;
        writer.text("(input).map(")?;
        writer.append(ty)?;
        return writer.text("::from)) }\n}\n");
    }
    export::write_aligned_admission(writer, "output_value")?;
    export::write_safety(writer, &[" the admitted destination is writable for the constant."])?;
    writer.text("    unsafe { output_value.write(")?;
    writer.append(ty)?;
    writer.text("::from(")?;
    writer.name(output.operation("VALUE"))?;
    writer.text(")) };\n    Ok(())\n}\n")
}

/// Names the value as a native type or the layout that C receives.
fn type_name(
    writer: &mut Source,
    records: &Records,
    form: &Form,
    root: Root,
    representation: Representation,
) -> Result<(), RenderError> {
    match form {
        Form::Compact(id) => {
            let record = records.values.get(id).ok_or(RenderError::Malformed)?;
            let path = if matches!(representation, Representation::Foreign) {
                &record.foreign
            } else {
                &record.native
            };
            writer.name(record::reference(path, root))
        }
        Form::Optional { payload, foreign: path } => {
            if matches!(representation, Representation::Foreign) {
                return writer.name(record::reference(path, root));
            }
            let record = records.values.get(payload).ok_or(RenderError::Malformed)?;
            writer.text("Option<")?;
            writer.name(record::reference(&record.native, root))?;
            writer.text(">")
        }
        Form::Product(product) => {
            let path = if matches!(representation, Representation::Foreign) {
                &product.foreign
            } else {
                &product.native
            };
            writer.name(record::reference(path, root))
        }
    }
}

/// Emits each admitted product and C option at its own declaration path.
fn write_type(
    package: &mut Package,
    records: &Records,
    form: &Form,
    representation: Representation,
    depth: Depth,
) -> Result<(), RenderError> {
    match form {
        Form::Compact(_) => Ok(()),
        Form::Optional { payload, foreign: path } => {
            if matches!(representation, Representation::Foreign) {
                write_optional(package, records, *payload, path)?;
            }
            Ok(())
        }
        Form::Product(product) => {
            let below = depth.descend().map_err(rust::too_deep)?;
            for (_, member) in &product.fields {
                write_type(package, records, member, representation, below)?;
            }
            let path = if matches!(representation, Representation::Foreign) {
                &product.foreign
            } else {
                &product.native
            };
            let module = type_module(package, path)?;
            if !module.locals.insert(path.name.clone()) {
                return Ok(());
            }
            let writer = &mut module.items;
            writer.doc("", "///", &format!("The fields of `{}`.", path.name))?;
            writer.text("#[derive(Debug, Clone, Copy)]\n")?;
            if matches!(representation, Representation::Foreign) {
                writer.text("#[repr(C)]\n")?;
            }
            writer.line(format_args!("pub struct {} {{\n", path.name))?;
            for (field, member) in &product.fields {
                writer.doc("    ", "///", &format!("The `{field}` field."))?;
                writer.line(format_args!("    pub {field}: "))?;
                type_name(writer, records, member, Root::Local, representation)?;
                writer.text(",\n")?;
            }
            writer.text("}\n\n")?;
            if matches!(representation, Representation::Foreign) {
                write_product_conversion(writer, records, product)?;
            }
            Ok(())
        }
    }
}

/// Creates the type's module and documents its admitted parent.
fn type_module<'package>(
    package: &'package mut Package,
    path: &ItemPath,
) -> Result<&'package mut Module, RenderError> {
    package::registry_docs(package, &path.module, &format!("`{}`", path.name))?;
    if path.module.first().is_some_and(|root| root == record::RESULTS) {
        let results = package.module(&[String::from(record::RESULTS)])?;
        if results.doc.is_empty() {
            results.doc = String::from("Decoded result types and their layouts.");
        }
    }
    let module = package.module(&path.module)?;
    if module.doc.is_empty() {
        module.doc = format!("The admitted record layout of `{}`.", path.name);
    }
    Ok(module)
}

/// Writes a native product into C fields with their common alignment.
fn write_product_conversion(
    writer: &mut Source,
    records: &Records,
    product: &Product,
) -> Result<(), RenderError> {
    let name = &product.foreign.name;
    writer.line(format_args!(
        "const _: () = assert!(align_of::<{name}>() == align_of::<u64>() && size_of::<{name}>() == "
    ))?;
    for (index, (_, field)) in product.fields.iter().enumerate() {
        if index != 0 {
            writer.text(" + ")?;
        }
        writer.text("size_of::<")?;
        type_name(writer, records, field, Root::Local, Representation::Foreign)?;
        writer.text(">()")?;
    }
    writer.text(", \"the frozen C product has consecutive aligned fields\");\n\nimpl From<")?;
    let native = record::reference(&product.native, Root::Interface);
    writer.name(native.clone())?;
    writer.line(format_args!("> for {name} {{\n    fn from(value: "))?;
    writer.name(native)?;
    writer.text(") -> Self {\n        Self {\n")?;
    for (field, member) in &product.fields {
        writer.line(format_args!("            {field}: "))?;
        type_name(writer, records, member, Root::Local, Representation::Foreign)?;
        writer.line(format_args!("::from(value.{field}),\n"))?;
    }
    writer.text("        }\n    }\n}\n")
}

/// Writes an optional compact record with the C union's full initialized object representation.
fn write_optional(
    package: &mut Package,
    records: &Records,
    payload: TypeId,
    path: &ItemPath,
) -> Result<(), RenderError> {
    let module = type_module(package, path)?;
    if !module.locals.insert(path.name.clone()) {
        return Ok(());
    }
    let record = records.values.get(&payload).ok_or(RenderError::Malformed)?;
    let native = record::reference(&record.native, Root::Interface);
    let foreign = record::reference(&record.foreign, Root::Local);
    let name = &path.name;
    let writer = &mut module.items;
    writer.doc("", "///", "An optional compact record in the frozen C carrier.")?;
    writer
        .line(format_args!("#[derive(Debug, Clone, Copy)]\n#[repr(C)]\npub struct {name} {{\n"))?;
    writer.text("    /// The SCALE option tag.\n    kind: u8,\n    /// Initialized alignment bytes before the C union.\n    padding: [u8; align_of::<")?;
    writer.name(foreign.clone())?;
    writer.text(">() - 1],\n    /// The union's sole payload, zero when absent.\n    value: ")?;
    writer.name(foreign.clone())?;
    writer.text(",\n}\n\n")?;
    writer.line(format_args!(
        "const _: () = assert!(core::mem::offset_of!({name}, value) == align_of::<"
    ))?;
    writer.name(foreign.clone())?;
    writer.line(format_args!(">() && size_of::<{name}>() == align_of::<"))?;
    writer.name(foreign.clone())?;
    writer.text(">() + size_of::<")?;
    writer.name(foreign.clone())?;
    writer.text(">(), \"the C union occupies its full aligned payload\");\n\nimpl From<Option<")?;
    writer.name(native.clone())?;
    writer.line(format_args!(">> for {name} {{\n    fn from(value: Option<"))?;
    writer.name(native.clone())?;
    writer.text(">) -> Self {\n        let (kind, payload) = match value {\n            Some(payload) => (1, payload),\n            None => (0, ")?;
    writer.name(native)?;
    writer.text(" { ")?;
    for field in &record.fields {
        writer.line(format_args!("{}: 0, ", field.name))?;
    }
    writer.text("}),\n        };\n        Self { kind, padding: [0; align_of::<")?;
    writer.name(foreign.clone())?;
    writer.text(">() - 1], value: ")?;
    writer.name(foreign)?;
    writer.text("::from(payload) }\n    }\n}\n")
}
