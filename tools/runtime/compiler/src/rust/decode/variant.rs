//! Decoded SCALE variants that carry no fields.
use metadata::registry::{TypeDef, TypeId};

use crate::growth;
use crate::header::layout::{FieldType, Scalar};
use crate::header::{Output, Target};
use crate::model::Model;
use crate::model::operation::OperationKind;
use crate::rust::import::{Reference, Root};
use crate::rust::naming::{self, ItemPath, TypeNames};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, decode, export, package, runtime_input, storage};

pub mod event;
pub(crate) mod scalar;

/// The module of the pallet error decoders.
const ERRORS: &str = "errors";

/// The function line limit, including the function and match around the arms.
const MATCH_ARMS: usize = 66;

/// An error's declared SCALE variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Variant {
    /// The name of the native variant.
    name: String,
    /// The upstream name.
    source: String,
    /// The encoded tag.
    index: u8,
}

const _: () = assert!(size_of::<Variant>() == 56, "two names and a SCALE index");

/// The operations with fieldless results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    PalletError,
    RuntimeApi,
    Storage,
}

/// A fieldless result and its C export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldlessOutput {
    /// The pallet or runtime API.
    namespace: String,
    /// The upstream qualified name.
    source: String,
    /// The operation family.
    family: Family,
    /// The module of the decoder.
    module: Vec<String>,
    /// The native error's declaration.
    item: ItemPath,
    /// The C names.
    output: Output,
    /// The named variants and their encoded tags.
    variants: Vec<Variant>,
}

impl FieldlessOutput {
    /// Returns the C export function name.
    pub(crate) fn function(&self) -> &str {
        &self.output.function
    }
}

/// Returns the inhabited fieldless results with a one-byte carrier.
pub fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    names: &TypeNames,
) -> Result<Vec<FieldlessOutput>, RenderError> {
    let mut results = Vec::new();
    // reason: the C target names the operations of the same model in order.
    for (operation, named) in model.operations.iter().zip(&target.operations) {
        let family = match operation.kind() {
            OperationKind::PalletError => Family::PalletError,
            OperationKind::RuntimeApi => Family::RuntimeApi,
            OperationKind::Storage => Family::Storage,
            OperationKind::Call
            | OperationKind::Constant
            | OperationKind::CustomValue
            | OperationKind::Event
            | OperationKind::Extension
            | OperationKind::Extrinsic
            | OperationKind::ViewFunction => continue,
        };
        let output = operation.output().ok_or(RenderError::Malformed)?;
        let output_names = named.output.as_ref().ok_or(RenderError::Malformed)?;
        let Some(variants) = fieldless(model, output, &named.source)? else { continue };
        let carrier = target
            .view_types
            .iter()
            .find(|layout| layout.name == output_names.ty)
            .ok_or(RenderError::Malformed)?;
        let [kind] = carrier.fields.as_slice() else { return Err(RenderError::Malformed) };
        if kind.name != "kind"
            || kind.ty != FieldType::Scalar(Scalar::U8)
            || kind.array_len.is_some()
        {
            return Err(RenderError::Malformed);
        }
        let index = model.type_index(output).ok_or(RenderError::Malformed)?;
        let mut item = names
            .get(crate::cast::widen_u32_to_usize(index))
            .ok_or(RenderError::Malformed)?
            .clone();
        let module = match family {
            Family::PalletError => {
                item.name = String::from("Kind");
                vec![String::from(ERRORS), naming::module_name(operation.name.namespace)?]
            }
            Family::RuntimeApi => runtime_input::module_path(operation)?,
            Family::Storage => rust::operation::module_path(storage::STORAGE, operation)?,
        };
        let result = FieldlessOutput {
            namespace: naming::text(operation.name.namespace),
            source: rust::operation::source(operation),
            family,
            module,
            item,
            output: output_names.clone(),
            variants,
        };
        growth::push(&mut results, result, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(results)
}

/// Returns the declared tags of an inhabited enum whose variants have no fields.
pub(crate) fn fieldless(
    model: &Model<'_>,
    output: TypeId,
    source: &str,
) -> Result<Option<Vec<Variant>>, RenderError> {
    let ty = model.type_by_id(output).ok_or(RenderError::Malformed)?;
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(None) };
    if variants.is_empty() {
        return Ok(None);
    }
    let mut lowered = Vec::new();
    for variant in variants.iter() {
        let variant = variant.map_err(|_view| RenderError::Malformed)?;
        if !variant.fields.is_empty() {
            return Ok(None);
        }
        let name = naming::variant_name(model, source, &ty.path, &variant, &variants)?;
        let lowered_variant =
            Variant { name, source: naming::text(variant.name), index: variant.index };
        growth::push(&mut lowered, lowered_variant, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    Ok(Some(lowered))
}

/// Writes the native enums and the decoders that consume the complete encoding.
pub fn write_interface(
    package: &mut Package,
    results: &[FieldlessOutput],
) -> Result<(), RenderError> {
    for error in results {
        package::registry_docs(package, &error.item.module, &component(error))?;
        let registry = package.module(&error.item.module)?;
        if registry.locals.insert(error.item.name.clone()) {
            write_enum(&mut registry.items, error)?;
        }
        let module = output_module(package, error)?;
        let _: bool = module.locals.insert(String::from("decode"));
        let writer = &mut module.items;
        let component = component(error);
        writer.doc("", "///", &format!("Decodes the entire SCALE encoding of the {component}."))?;
        writer.text("pub fn decode(encoded: &[u8]) -> Result<")?;
        writer.name(enum_type(error))?;
        writer.text(", ")?;
        writer.name(decode::error(Root::Local))?;
        writer.text("> {\n    ")?;
        writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
        writer.text("(encoded, ")?;
        writer.name(enum_type(error))?;
        writer.text("::read)\n}\n")?;
    }
    Ok(())
}

/// Returns the documented source of the native result.
fn component(output: &FieldlessOutput) -> String {
    match output.family {
        Family::PalletError => format!("`{}` pallet error", output.namespace),
        Family::RuntimeApi => format!("`{}` result", output.source),
        Family::Storage => format!("`{}` stored value", output.source),
    }
}

/// Returns the import of the native result type.
fn enum_type(error: &FieldlessOutput) -> Reference {
    let mut path = error.item.module.clone();
    path.push(error.item.name.clone());
    Reference { root: Root::Local, path }
}

/// Writes the native enum and its prefix reader.
fn write_enum(writer: &mut Source, error: &FieldlessOutput) -> Result<(), RenderError> {
    let name = &error.item.name;
    let doc = match error.family {
        Family::PalletError => format!("An error of the `{}` pallet.", error.namespace),
        Family::RuntimeApi => format!("The result of `{}`.", error.source),
        Family::Storage => format!("The stored value of `{}`.", error.source),
    };
    write_kind(writer, name, &error.namespace, &doc, &error.variants)
}

/// Writes the checked one-byte tag and its prefix decoder.
pub(crate) fn write_kind(
    writer: &mut Source,
    name: &str,
    namespace: &str,
    doc: &str,
    variants: &[Variant],
) -> Result<(), RenderError> {
    writer.doc("", "///", doc)?;
    writer.line(format_args!(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n#[repr(u8)]\npub enum {name} {{\n"
    ))?;
    let mut ordered: Vec<&Variant> = variants.iter().collect();
    if name.ends_with("Error") {
        ordered.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    }
    for variant in ordered {
        writer.doc("    ", "///", &format!("The upstream `{}` variant.", variant.source))?;
        writer.line(format_args!("    {} = {},\n", variant.name, variant.index))?;
    }
    writer.line(format_args!("}}\n\nconst _: () = assert!(size_of::<{name}>() == 1 && align_of::<{name}>() == 1, \"one SCALE tag byte\");\n\n"))?;
    write_kind_reader(writer, name, namespace, variants)
}

/// Adds the prefix decoder to a declared fieldless enum.
pub(crate) fn write_kind_reader(
    writer: &mut Source,
    name: &str,
    namespace: &str,
    variants: &[Variant],
) -> Result<(), RenderError> {
    writer.line(format_args!("impl {name} {{\n"))?;
    writer.doc("    ", "///", "Reads the variant at the front of `input`.")?;
    if variants.len() > MATCH_ARMS {
        writer.line(format_args!(
            "    #[expect(clippy::too_many_lines, reason = \"one arm for each {namespace}::{name} variant\")]\n"
        ))?;
    }
    writer.text("    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n        let (tag, rest) = ")?;
    writer.name(Reference::new(Root::Local, &["fixed", "scalar"]))?;
    writer.text("::<u8>(input)?;\n        let kind = match tag {\n")?;
    for variant in variants {
        writer.line(format_args!("            {} => Self::{},\n", variant.index, variant.name))?;
    }
    writer.text("            _ => return Err(")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("::InvalidTag),\n        };\n        Ok((kind, rest))\n    }\n}\n")
}

/// Writes the C tag of a native enum whose layout is not used by the C boundary.
pub(crate) fn write_tag_number(
    writer: &mut Source,
    native: &Reference,
    variants: &[Variant],
    value: &str,
) -> Result<(), RenderError> {
    writer.line(format_args!("match {value} {{\n"))?;
    for variant in variants {
        writer.text("                ")?;
        writer.name(native.clone())?;
        writer.line(format_args!("::{} => {},\n", variant.name, variant.index))?;
    }
    writer.text("            }")
}

/// Returns the pallet module after documenting it and its parent.
fn output_module<'package>(
    package: &'package mut Package,
    error: &FieldlessOutput,
) -> Result<&'package mut rust::source::Module, RenderError> {
    match error.family {
        Family::PalletError => {
            package.module(&[String::from(ERRORS)])?.doc = String::from("Pallet error decoders.");
            package.module(&error.module)?.doc =
                format!("The errors of the `{}` pallet.", error.namespace);
        }
        Family::RuntimeApi => {
            runtime_input::document(package, &error.module, &error.namespace, &error.source)?;
        }
        Family::Storage => {
            storage::describe(package, &error.module, &error.namespace)?;
            package.module(&error.module)?.doc = format!("The storage entry `{}`.", error.source);
        }
    }
    package.module(&error.module)
}

/// Writes the C error carriers and exports.
pub fn write_exports(
    package: &mut Package,
    results: &[FieldlessOutput],
) -> Result<(), RenderError> {
    for error in results {
        let module = output_module(package, error)?;
        let name = match error.family {
            Family::PalletError => "PalletError",
            Family::RuntimeApi | Family::Storage => error.item.name.as_str(),
        };
        let _: bool = module.locals.insert(String::from(name));
        let _: bool = module.locals.insert(error.output.function.clone());
        let writer = &mut module.items;
        writer.doc("", "///", &format!("The header's `{}`.", error.output.ty))?;
        writer.line(format_args!("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n#[repr(C)]\npub struct {name} {{\n    /// The SCALE index of the decoded variant.\n    pub kind: "))?;
        writer.name(export::interface(enum_type(error)))?;
        writer.text(",\n}\n\n")?;
        writer.line(format_args!("const _: () = assert!(size_of::<{name}>() == 1 && align_of::<{name}>() == 1, \"one C tag byte\");\n\n"))?;
        writer.doc("", "///", &format!("Decodes the entire SCALE encoding of the {}.\n\n# Safety\n\nThe non-null, nonempty input is readable and remains stable. A non-null destination holds one writable value.", component(error)))?;
        writer.line(format_args!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(encoded: ",
            error.output.function
        ))?;
        writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        writer.text(", output_value: ")?;
        let mut kind = Source::EMPTY;
        kind.text(name)?;
        export::write_pointer(writer, &kind)?;
        writer.text(") -> ")?;
        writer.name(export::status())?;
        writer.text(" {\n")?;
        export::write_safety(
            writer,
            &[" the caller lends the input and the writable destination."],
        )?;
        writer.text("    ")?;
        writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
        writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
        writer.doc("", "///", "Admits the destination and decodes the variant.\n\n# Safety\n\nThe caller lends the input and writable destination.")?;
        writer.text("unsafe fn decode_output(encoded: ")?;
        writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        writer.text(", output_value: ")?;
        export::write_pointer(writer, &kind)?;
        writer.text(") -> Result<(), ")?;
        writer.name(export::status())?;
        writer.text("> {\n")?;
        export::write_safety(
            writer,
            &[" the caller lends the input and the writable destination."],
        )?;
        writer.text("    unsafe { ")?;
        writer.name(Reference::new(Root::Local, &[decode::export::DECODE, "read_layout"]))?;
        writer.text("(encoded, output_value, |input| ")?;
        let mut path = error.module.clone();
        path.push(String::from("decode"));
        writer.name(Reference { root: Root::Interface, path })?;
        writer.line(format_args!("(input).map(|kind| {name} {{ kind }})) }}\n}}\n"))?;
    }
    Ok(())
}
