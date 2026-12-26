//! Results made of compact integer fields, with a separate fixed C layout.

extern crate alloc;

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BTreeSet};

use metadata::depth::Depth;
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::Target;
use crate::header::layout::{FieldType, Scalar};
use crate::model::Model;
use crate::model::operation::{Operation, OperationDefinition};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{Element, Layouts};
use crate::rust::naming::{self, ItemPath, TypeNames};
use crate::rust::sequence::compact::{self, Compact};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, decode, export, operation, package, storage};
use crate::{cast, growth};

mod nested;

/// The C modules that hold the compact result carriers.
const RESULTS: &str = "results";

/// A decoded field and the existing carrier of its compact.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Field {
    /// The field's name in the native and C records.
    name: String,
    /// Its C carrier and prefix reader.
    compact: Compact,
}

const _: () = assert!(size_of::<Field>() == 120, "a field name and its compact carrier");

/// The native and C forms of one compact record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Record {
    /// The scale-info type.
    native: ItemPath,
    /// Its decoded C mirror.
    foreign: ItemPath,
    /// The C declaration of the mirror.
    c_name: String,
    /// The fields in SCALE order.
    fields: Vec<Field>,
}

/// The source and decoded value of a compact result.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Input {
    /// Embedded metadata bytes decoded into their constant field values.
    Constant(Vec<u64>),
    /// Encoded bytes supplied by the caller.
    Encoded,
}

/// The native operation and its frozen C export.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OperationOutput {
    /// The type of the result.
    record: TypeId,
    /// The function in the C header.
    export: String,
    /// The upstream name.
    source: String,
    /// The pallet name.
    pallet: String,
    /// The module of the operation.
    module: Vec<String>,
    /// Where the encoded value comes from.
    input: Input,
}

const _: () =
    assert!(size_of::<OperationOutput>() == 128, "three names, a module, an input and a type id");

/// The admitted compact record types and result operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Records {
    /// The types, by their original ids.
    values: BTreeMap<TypeId, Record>,
    /// The operations that read them.
    outputs: Vec<OperationOutput>,
    /// Composite results that contain compact records.
    nested: Vec<nested::Output>,
}

impl Record {
    /// Names the decoded native record from this package.
    pub(crate) fn native(&self, root: Root) -> Reference {
        reference(&self.native, root)
    }

    /// Names the frozen C record from the C package.
    pub(crate) fn mirror(&self) -> Reference {
        reference(&self.foreign, Root::Local)
    }

    /// Returns the layout of the consecutive compact carriers.
    pub(crate) fn layout(&self, layouts: &Layouts) -> Result<(u32, u32), RenderError> {
        let (unit, align) = layouts.element_layout(&Element::Scalar(Scalar::U64))?;
        let count =
            u32::try_from(self.fields.len()).map_err(|_failure| RenderError::SizeOverflow)?;
        let size = unit.checked_mul(count).ok_or(RenderError::SizeOverflow)?;
        Ok((size, align))
    }
}

/// Names the native and C representations of an emitted compact record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Carrier {
    /// The native record with the compact prefix reader.
    pub native: ItemPath,
    /// The C representation of the decoded record.
    pub foreign: ItemPath,
    /// The size of both representations.
    pub size: u32,
}

const _: () = assert!(size_of::<Carrier>() == 104, "the paths and size of the record");

impl Records {
    /// Finds the existing reader and C mirror of this compact record.
    pub(crate) fn decoded(&self, id: TypeId, name: &str) -> Option<&Record> {
        let record = self.values.get(&id)?;
        if record.c_name != name {
            return None;
        }
        let available = self
            .outputs
            .iter()
            .any(|output| output.record == id && matches!(output.input, Input::Encoded));
        if available { Some(record) } else { None }
    }

    /// Returns the number of result exports.
    pub(crate) const fn len(&self) -> usize {
        self.outputs.len().saturating_add(self.nested.len())
    }

    /// Returns the C export function names emitted for compact records.
    pub(crate) fn functions(&self) -> impl Iterator<Item = &str> {
        self.outputs
            .iter()
            .map(|output| output.export.as_str())
            .chain(self.nested.iter().map(nested::Output::export))
    }

    /// Returns whether a runtime decoder needs the fixed support.
    pub(crate) fn needs_decode(&self) -> bool {
        self.outputs.iter().any(|output| matches!(output.input, Input::Encoded))
            || self.nested.iter().any(nested::Output::reads_input)
    }

    /// Returns the readers and C layout of an already emitted compact record.
    pub(crate) fn carrier(
        &self,
        layouts: &Layouts,
        id: TypeId,
        c_name: &str,
    ) -> Result<Option<Carrier>, RenderError> {
        let Some(record) = self.decoded(id, c_name) else { return Ok(None) };
        let (size, _) = record.layout(layouts)?;
        Ok(Some(Carrier { native: record.native.clone(), foreign: record.foreign.clone(), size }))
    }
}

/// Derives compact numeric records with admitted padding-free C mirrors.
pub fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &Layouts,
    names: &TypeNames,
) -> Result<Records, RenderError> {
    let mut result = Records { values: BTreeMap::new(), outputs: Vec::new(), nested: Vec::new() };
    // reason: the C target names the operations of this same admitted model in order.
    for (operation, named) in model.operations.iter().zip(&target.operations) {
        let Some((id, bytes)) = source_input(operation) else { continue };
        let decoder = named.output.as_ref().ok_or(RenderError::Malformed)?;
        let record = match result.values.entry(id) {
            Entry::Occupied(existing) => existing.into_mut(),
            Entry::Vacant(place) => {
                let Some(record) = admit_type(model, target, layouts, names, id, &decoder.ty)?
                else {
                    continue;
                };
                place.insert(record)
            }
        };
        if decoder.ty != record.c_name {
            continue;
        }
        let input = match bytes {
            Some(bytes) => Input::Constant(read_literal(bytes, record.fields.len())?),
            None => Input::Encoded,
        };
        let family = if bytes.is_some() { operation::CONSTANTS } else { storage::STORAGE };
        let output = OperationOutput {
            record: id,
            export: decoder.function.clone(),
            source: operation::source(operation),
            pallet: naming::text(operation.name.namespace),
            module: operation::module_path(family, operation)?,
            input,
        };
        growth::push(&mut result.outputs, output, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    nested::lower(&mut result, model, target, layouts, names)?;
    Ok(result)
}

/// Returns the output type and any constant encoding the metadata supplies.
fn source_input<'metadata>(
    operation: &Operation<'metadata>,
) -> Option<(TypeId, Option<&'metadata [u8]>)> {
    match operation.definition {
        OperationDefinition::Constant { output, value } => Some((output, Some(value))),
        OperationDefinition::Storage { output, parameters: _, prefix: _, hashers: _ } => {
            Some((output, None))
        }
        OperationDefinition::Call { parameters: _, indices: _ }
        | OperationDefinition::CustomValue { output: _, value: _ }
        | OperationDefinition::Event { output: _ }
        | OperationDefinition::Extension { parameters: _, implicit_version: _ }
        | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
        | OperationDefinition::PalletError { output: _ }
        | OperationDefinition::RuntimeApi { parameters: _, output: _ }
        | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => None,
    }
}

/// Returns the all-compact u64 record of this output, if admitted.
fn admit_type(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &Layouts,
    names: &TypeNames,
    id: TypeId,
    c_name: &str,
) -> Result<Option<Record>, RenderError> {
    let ty = model.require(id).map_err(RenderError::Model)?;
    let TypeDef::Composite(fields) = ty.source.type_def else { return Ok(None) };
    if fields.len() < 2 {
        return Ok(None);
    }
    let Some(native) = names.for_id(model, id) else { return Ok(None) };
    let Some(mirror) = target.view_types.iter().find(|view| view.name == c_name) else {
        return Ok(None);
    };
    if mirror.fields.len() != cast::widen_u32_to_usize(fields.len()) {
        return Ok(None);
    }
    let mut decoded = Vec::new();
    let mut seen = BTreeSet::new();
    // reason: the C record and metadata have the same field count, checked above.
    for (source, foreign) in fields.iter().zip(&mirror.fields) {
        let source = source.map_err(|_fault| RenderError::Malformed)?;
        let Some(field) = lower_field(model, target, layouts, &source, foreign)? else {
            return Ok(None);
        };
        if !seen.insert(field.name.clone()) {
            return Err(RenderError::ImportCollision);
        }
        growth::push(&mut decoded, field, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    let short_name =
        c_name.strip_prefix(&target.runtime_name.type_prefix).ok_or(RenderError::Malformed)?;
    let foreign = ItemPath {
        module: vec![String::from(RESULTS), naming::module_name(short_name.as_bytes())?],
        name: native.name.clone(),
    };
    Ok(Some(Record {
        native: native.clone(),
        foreign,
        c_name: String::from(c_name),
        fields: decoded,
    }))
}

/// Returns a compact C field with an unsigned 64-bit value and no padding.
fn lower_field(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &Layouts,
    source: &metadata::registry::field::Field<'_>,
    foreign: &crate::header::layout::Field,
) -> Result<Option<Field>, RenderError> {
    let definition = model.require(source.ty).map_err(RenderError::Model)?;
    let TypeDef::Compact(inner) = definition.source.type_def else { return Ok(None) };
    let below = Depth::ROOT.descend().map_err(rust::too_deep)?;
    let primitive = metadata::value::compact_primitive(&model.table(), inner, below)
        .map_err(|_fault| RenderError::Malformed)?;
    let FieldType::Named(c_name) = &foreign.ty else { return Ok(None) };
    if primitive != Some(Primitive::U64) || foreign.array_len.is_some() {
        return Ok(None);
    }
    let Some(compact) = compact::lower_named(target, layouts, c_name)? else { return Ok(None) };
    if *compact.element() != Element::Scalar(Scalar::U64) {
        return Ok(None);
    }
    let Some(raw_name) = source.name else { return Ok(None) };
    if crate::names::c_field_identifier(raw_name).map_err(RenderError::Name)? != foreign.name {
        return Ok(None);
    }
    let name = naming::field_name(raw_name)?;
    Ok(Some(Field { name, compact }))
}

/// Reads every compact in an admitted numeric literal and requires full consumption.
fn read_literal(input: &[u8], fields: usize) -> Result<Vec<u64>, RenderError> {
    let (values, rest) = read_prefix(input, fields)?;
    if !rest.is_empty() {
        return Err(RenderError::Malformed);
    }
    Ok(values)
}

/// Reads a compact record prefix, leaving the following fields unread.
fn read_prefix(mut input: &[u8], fields: usize) -> Result<(Vec<u64>, &[u8]), RenderError> {
    let mut values = growth::with_room(fields, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    for _ in 0..fields {
        let (value, rest) =
            scale::compact::decode::<u64>(input).map_err(|_fault| RenderError::Malformed)?;
        growth::push(&mut values, value, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        input = rest;
    }
    Ok((values, input))
}

/// Writes the native results and the operations that produce them.
pub fn write_interface(
    package: &mut Package,
    layouts: &Layouts,
    records: &Records,
) -> Result<(), RenderError> {
    for (&id, record) in &records.values {
        for field in &record.fields {
            compact::write(package, layouts, &field.compact)?;
        }
        let needs_reader = records
            .outputs
            .iter()
            .any(|output| output.record == id && matches!(output.input, Input::Encoded));
        write_type(package, record)?;
        if needs_reader {
            let writer = &mut package.module(&record.native.module)?.items;
            write_reader(writer, record)?;
        }
    }
    for output in &records.outputs {
        let record = records.values.get(&output.record).ok_or(RenderError::Malformed)?;
        let module = output_module(package, output)?;
        let name = match output.input {
            Input::Constant(_) => "VALUE",
            Input::Encoded => "decode",
        };
        let _: bool = module.locals.insert(String::from(name));
        write_native(&mut module.items, output, record)?;
    }
    nested::write_interface(package, records)
}

/// Declares the native record when nothing already emits it as an input.
fn write_type(package: &mut Package, record: &Record) -> Result<(), RenderError> {
    package::registry_docs(package, &record.native.module, &format!("`{}`", record.native.name))?;
    let module = package.module(&record.native.module)?;
    if !module.locals.insert(record.native.name.clone()) {
        return Ok(());
    }
    let writer = &mut module.items;
    writer.doc("", "///", &format!("The value of `{}`.", record.native.name))?;
    writer.line(format_args!(
        "#[derive(Debug, Clone, Copy)]\npub struct {} {{\n",
        record.native.name,
    ))?;
    for field in &record.fields {
        writer.doc(
            "    ",
            "///",
            &format!("The value of the upstream `{}` compact.", field.name),
        )?;
        writer.line(format_args!("    pub {}: u64,\n", field.name))?;
    }
    writer.text("}\n\n")
}

/// Writes the record's prefix reader using the existing compact field readers.
fn write_reader(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    writer.line(format_args!("impl {} {{\n", record.native.name))?;
    writer.doc("    ", "///", "Reads the compact fields in order.")?;
    writer.text("    pub(crate) fn read(encoded: &[u8]) -> Result<(Self, &[u8]), ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n        let rest = encoded;\n")?;
    for field in &record.fields {
        let binding = decode::local_binding(&field.name);
        writer.line(format_args!("        let ({binding}, rest) = "))?;
        writer.name(field.compact.reference(Root::Local))?;
        writer.text("::decode(rest)?;\n")?;
    }
    writer.text("        Ok((Self { ")?;
    for field in &record.fields {
        let binding = decode::local_binding(&field.name);
        writer.line(format_args!("{}: {binding}.value, ", field.name))?;
    }
    writer.text("}, rest))\n    }\n}\n")
}

/// Writes the constant or whole-input entry of this record.
fn write_native(
    writer: &mut Source,
    output: &OperationOutput,
    record: &Record,
) -> Result<(), RenderError> {
    match &output.input {
        Input::Constant(values) => {
            writer.doc("", "///", &format!("The decoded value of `{}`.", output.source))?;
            writer.text("pub const VALUE: ")?;
            writer.name(reference(&record.native, Root::Local))?;
            writer.text(" = ")?;
            writer.name(reference(&record.native, Root::Local))?;
            writer.text(" { ")?;
            // reason: there is one literal for each field, read in that order.
            for (field, value) in record.fields.iter().zip(values) {
                writer.line(format_args!(
                    "{}: {}, ",
                    field.name,
                    rust::constant::grouped(&format!("{value}"))
                ))?;
            }
            writer.text("};\n")
        }
        Input::Encoded => {
            writer.doc("", "///", &format!("Decodes all the bytes of `{}`.", output.source))?;
            writer.text("pub fn decode(encoded: &[u8]) -> Result<")?;
            writer.name(reference(&record.native, Root::Local))?;
            writer.text(", ")?;
            writer.name(decode::error(Root::Local))?;
            writer.text("> {\n    ")?;
            writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
            writer.text("(encoded, ")?;
            writer.name(reference(&record.native, Root::Local))?;
            writer.text("::read)\n}\n")
        }
    }
}

/// Writes the C layouts and exports of the compact records.
pub fn write_exports(package: &mut Package, records: &Records) -> Result<(), RenderError> {
    for record in records.values.values() {
        write_mirror(package, record)?;
    }
    for output in &records.outputs {
        let record = records.values.get(&output.record).ok_or(RenderError::Malformed)?;
        let module = output_module(package, output)?;
        let _: bool = module.locals.insert(output.export.clone());
        write_export(&mut module.items, output, record)?;
    }
    nested::write_exports(package, records)
}

/// Writes the padding-free C mirror and conversion from the native record.
fn write_mirror(package: &mut Package, record: &Record) -> Result<(), RenderError> {
    package.module(&[String::from(RESULTS)])?.doc =
        String::from("C layouts of decoded compact records.");
    let module = package.module(&record.foreign.module)?;
    module.doc = format!("The C layout `{}`.", record.c_name);
    let name = &record.foreign.name;
    let _: bool = module.locals.insert(name.clone());
    let writer = &mut module.items;
    writer.doc("", "///", &format!("The frozen C carrier `{}`.", record.c_name))?;
    writer
        .line(format_args!("#[derive(Debug, Clone, Copy)]\n#[repr(C)]\npub struct {name} {{\n"))?;
    for field in &record.fields {
        writer.doc("    ", "///", &format!("The decoded `{}` compact.", field.name))?;
        writer.line(format_args!("    pub {}: ", field.name))?;
        writer.name(field.compact.reference(Root::Interface))?;
        writer.text(",\n")?;
    }
    writer.line(format_args!("}}\n\nconst _: () = assert!(size_of::<{name}>() == {} * size_of::<u64>() && align_of::<{name}>() == align_of::<u64>(), \"consecutive C compact values\");\n\n", record.fields.len()))?;
    write_conversion(writer, record)
}

/// Writes the conversion of native fields to their C compact carriers.
fn write_conversion(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    let native = reference(&record.native, Root::Interface);
    writer.text("impl From<")?;
    writer.name(native.clone())?;
    writer.line(format_args!("> for {} {{\n    fn from(value: ", record.foreign.name))?;
    writer.name(native)?;
    writer.text(") -> Self {\n        Self {\n")?;
    for field in &record.fields {
        writer.line(format_args!("            {}: ", field.name))?;
        writer.name(field.compact.reference(Root::Interface))?;
        writer.line(format_args!(" {{ value: value.{} }},\n", field.name))?;
    }
    writer.text("        }\n    }\n}\n")
}

/// Writes the exact C declaration and publishes only the complete result.
fn write_export(
    writer: &mut Source,
    output: &OperationOutput,
    record: &Record,
) -> Result<(), RenderError> {
    let encoded = match output.input {
        Input::Constant(_) => "",
        Input::Encoded => "The non-null input is readable for its length and stays stable. ",
    };
    let mut ty = Source::EMPTY;
    ty.name(reference(&record.foreign, Root::Local))?;
    writer.doc("", "///", &format!("Writes the decoded value of `{}`.\n\n# Safety\n\n{encoded}The non-null destination is writable for one value.", output.source))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(",
        output.export
    ))?;
    if matches!(output.input, Input::Encoded) {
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
    if matches!(output.input, Input::Encoded) {
        writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
        writer.doc("", "///", "Admits the destination and decodes the record.\n\n# Safety\n\nThe caller lends the input and writable destination.")?;
        writer.text("unsafe fn decode_output(encoded: ")?;
        writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        writer.text(", output_value: ")?;
        export::write_pointer(writer, &ty)?;
        writer.text(") -> Result<(), ")?;
        writer.name(export::status())?;
        writer.text("> {\n")?;
        write_decode(writer, output, record)
    } else {
        writer.text("(unsafe { write_constant(output_value) })\n}\n\n")?;
        writer.doc("", "///", "Admits the destination and writes the constant.\n\n# Safety\n\nThe non-null destination is writable for one value.")?;
        writer.text("unsafe fn write_constant(output_value: ")?;
        export::write_pointer(writer, &ty)?;
        writer.text(") -> Result<(), ")?;
        writer.name(export::status())?;
        writer.text("> {\n")?;
        write_constant(writer, output, record)
    }
}

/// Writes the C publication of an admitted constant.
fn write_constant(
    writer: &mut Source,
    output: &OperationOutput,
    record: &Record,
) -> Result<(), RenderError> {
    export::write_aligned_admission(writer, "output_value")?;
    export::write_safety(
        writer,
        &[" the admitted destination is writable for the decoded value."],
    )?;
    writer.text("    unsafe { output_value.write(")?;
    writer.name(reference(&record.foreign, Root::Local))?;
    writer.text("::from(")?;
    writer.name(operation_item(output, "VALUE"))?;
    writer.text(")) };\n    Ok(())\n}\n")
}

/// Writes the C admission and decoding of a caller-provided record.
fn write_decode(
    writer: &mut Source,
    output: &OperationOutput,
    record: &Record,
) -> Result<(), RenderError> {
    export::write_safety(writer, &[" the caller lends the input and the writable destination."])?;
    writer.text("    unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[decode::export::DECODE, "read_layout"]))?;
    writer.text("(encoded, output_value, |input| ")?;
    writer.name(operation_item(output, "decode"))?;
    writer.text("(input).map(")?;
    writer.name(reference(&record.foreign, Root::Local))?;
    writer.text("::from)) }\n}\n")
}

/// Returns the module of the result and documents any new ancestors.
fn output_module<'package>(
    package: &'package mut Package,
    output: &OperationOutput,
) -> Result<&'package mut rust::source::Module, RenderError> {
    match output.input {
        Input::Constant(_) => {
            package.module(&[String::from(operation::CONSTANTS)])?.doc =
                String::from("The constants of the pallets, decoded from the metadata, by pallet.");
            let pallet = output.module.get(..2).ok_or(RenderError::Malformed)?;
            package.module(pallet)?.doc =
                format!("The constants of the pallet `{}`.", output.pallet);
        }
        Input::Encoded => storage::describe(package, &output.module, &output.pallet)?,
    }
    let module = package.module(&output.module)?;
    module.doc = format!("The compact result of `{}`.", output.source);
    Ok(module)
}

/// Returns one item in the native operation module.
fn operation_item(output: &OperationOutput, item: &str) -> Reference {
    let mut path = output.module.clone();
    path.push(String::from(item));
    Reference { root: Root::Interface, path }
}

/// Returns the name of an item in the given package.
fn reference(item: &ItemPath, root: Root) -> Reference {
    let mut path = item.module.clone();
    path.push(item.name.clone());
    Reference { root, path }
}
