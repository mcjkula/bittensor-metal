//! Whole-input decoders for results with nested C unions.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::depth::Depth;

use crate::growth;
use crate::header::{self, Target};
use crate::model::operation::{Operation, OperationKind};
use crate::rust::decode::variant::event::payload::Lower;
use crate::rust::decode::variant::event::record::Record;
use crate::rust::decode::variant::event::tagged::Tagged;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Source, Visibility};
use crate::rust::{self, RenderError, decode, export, operation, runtime_input, storage};

/// A whole result using the same layout projection as a nested event field.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Projection {
    Variant(Box<Tagged>),
    Composite(Box<Record>),
}

impl Projection {
    /// Returns the interface type independently of the C carrier.
    fn native(&self) -> Reference {
        match self {
            Self::Variant(tagged) => tagged.reference(Root::Local),
            Self::Composite(record) => record.native(Root::Local),
        }
    }

    /// Reports whether the decoded result borrows its input.
    fn is_borrowed(&self) -> bool {
        match self {
            Self::Variant(tagged) => tagged.is_borrowed(),
            Self::Composite(record) => record.is_borrowed(),
        }
    }

    /// Returns the C carrier shared with any occurrence of this value in an event.
    fn mirror(&self) -> Reference {
        match self {
            Self::Variant(tagged) => tagged.mirror(),
            Self::Composite(record) => record.mirror(),
        }
    }

    /// Writes a reference to the existing prefix decoder.
    fn write_reader(&self, writer: &mut Source, module: &[String]) -> Result<(), RenderError> {
        match self {
            Self::Variant(tagged) => writer.name(tagged.reader()),
            Self::Composite(record) => {
                write_reference(writer, module, record.native(Root::Local))?;
                writer.text("::read")
            }
        }
    }
}

/// A runtime API or storage entry reading the full encoding of a projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultOutput {
    function: String,
    module: Vec<String>,
    source: String,
    namespace: String,
    family: OperationKind,
    projection: Projection,
}

impl ResultOutput {
    /// Reports whether this result needs the prefix reader of a typed cursor.
    pub(crate) fn borrows(&self, cursor: &str) -> bool {
        match &self.projection {
            Projection::Variant(tagged) => tagged.borrows(cursor),
            Projection::Composite(record) => record.borrows(cursor),
        }
    }
}

/// Returns the result operations lowered through nested variant or composite projections.
pub(crate) fn lower(
    context: &Lower<'_, '_>,
    target: &Target<'_>,
    lowered: &mut BTreeSet<String>,
) -> Result<Vec<ResultOutput>, RenderError> {
    let mut outputs = Vec::new();
    // reason: the C declarations preserve the model operation order.
    for (operation, named) in context.model.operations.iter().zip(&target.operations) {
        if !matches!(
            operation.kind(),
            OperationKind::Storage | OperationKind::RuntimeApi | OperationKind::ViewFunction
        ) {
            continue;
        }
        let Some(decoder) = named.output.as_ref() else { continue };
        if lowered.contains(&decoder.function) {
            continue;
        }
        let Some(output) = lower_output(context, operation, decoder)? else { continue };
        let _: bool = lowered.insert(output.function.clone());
        growth::push(&mut outputs, output, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(outputs)
}

/// Resolves the model type and its existing C projection.
fn lower_output(
    context: &Lower<'_, '_>,
    operation: &Operation<'_>,
    decoder: &header::Output,
) -> Result<Option<ResultOutput>, RenderError> {
    let id = operation.output().ok_or(RenderError::Malformed)?;
    let family = operation.kind();
    let module = match family {
        OperationKind::Storage => operation::module_path(storage::STORAGE, operation)?,
        OperationKind::ViewFunction => {
            operation::module_path(operation::VIEW_FUNCTIONS, operation)?
        }
        OperationKind::Call
        | OperationKind::Constant
        | OperationKind::CustomValue
        | OperationKind::Event
        | OperationKind::Extension
        | OperationKind::Extrinsic
        | OperationKind::PalletError
        | OperationKind::RuntimeApi => runtime_input::module_path(operation)?,
    };
    let ty = context.model.require(id).map_err(RenderError::Model)?;
    let index = context.model.type_index(id).ok_or(RenderError::Malformed)?;
    let position = if context.names.get(crate::cast::widen_u32_to_usize(index)).is_some() {
        None
    } else if family == OperationKind::Storage && ty.path.is_empty() {
        let name = crate::names::identifier(operation.name.operation, crate::names::Case::Pascal)
            .map_err(RenderError::Name)?;
        Some(ItemPath { module: module.clone(), name })
    } else if !ty.path.is_empty() {
        let stem = decoder
            .ty
            .strip_prefix(context.type_prefix)
            .ok_or(RenderError::Malformed)?
            .trim_end_matches("View")
            .trim_end_matches("Value");
        let leaf = ty.path.last().ok_or(RenderError::Malformed)?;
        let name = naming::spell(leaf, crate::names::Case::Pascal)?;
        Some(ItemPath {
            module: vec![
                String::from(naming::REGISTRY),
                String::from("records"),
                naming::module_name(stem.as_bytes())?,
            ],
            name,
        })
    } else {
        None
    };
    let projection = if let Some(tagged) = Tagged::lower(context, &decoder.ty, id, Depth::ROOT)? {
        Projection::Variant(Box::new(tagged))
    } else if let Some(record) =
        Record::lower_at(context, &decoder.ty, id, Depth::ROOT, position.as_ref())?
    {
        Projection::Composite(Box::new(record))
    } else {
        return Ok(None);
    };
    let output = ResultOutput {
        function: decoder.function.clone(),
        module,
        source: operation::source(operation),
        namespace: naming::text(operation.name.namespace),
        family,
        projection,
    };
    Ok(Some(output))
}

/// Collects the fixed layouts decoded by the projections.
pub(crate) fn layouts(
    outputs: &[ResultOutput],
    indices: &mut Vec<usize>,
) -> Result<(), RenderError> {
    for output in outputs {
        match &output.projection {
            Projection::Variant(tagged) => tagged.layouts(indices)?,
            Projection::Composite(record) => record.layouts(indices)?,
        }
    }
    Ok(())
}

/// Emits the native type graph and complete-input decoders.
pub(crate) fn write_interface(
    package: &mut Package,
    layouts: &Layouts,
    outputs: &[ResultOutput],
) -> Result<(), RenderError> {
    for output in outputs {
        match &output.projection {
            Projection::Variant(tagged) => {
                tagged.write_interface(package, layouts, Visibility::Private)?
            }
            Projection::Composite(record) => {
                record.write_interface(package, layouts, Visibility::Private)?;
            }
        }
        describe(package, output)?;
        let module = package.module(&output.module)?;
        let _: bool = module.locals.insert(String::from("decode"));
        let writer = &mut module.items;
        writer.doc(
            "",
            "///",
            &format!("Decodes the complete SCALE result of `{}`.", output.source),
        )?;
        writer.text("pub fn decode(input: &[u8]) -> Result<")?;
        write_reference(writer, &output.module, output.projection.native())?;
        if output.projection.is_borrowed() {
            writer.text("<'_>")?;
        }
        writer.text(", ")?;
        writer.name(decode::error(Root::Local))?;
        writer.text("> {\n    ")?;
        writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
        writer.text("(input, ")?;
        output.projection.write_reader(writer, &output.module)?;
        writer.text(")\n}\n")?;
    }
    Ok(())
}

/// Emits the frozen C type graph and the admission and publication exports.
pub(crate) fn write_exports(
    package: &mut Package,
    layouts: &Layouts,
    outputs: &[ResultOutput],
) -> Result<(), RenderError> {
    for output in outputs {
        match &output.projection {
            Projection::Variant(tagged) => tagged.write_mirror(package, layouts)?,
            Projection::Composite(record) => record.write_mirror(package, layouts)?,
        }
        describe(package, output)?;
        let module = package.module(&output.module)?;
        let _: bool = module.locals.insert(output.function.clone());
        write_export(&mut module.items, output)?;
    }
    Ok(())
}

/// Uses the same admission and publication as the other complete layout decoders.
fn write_export(writer: &mut Source, output: &ResultOutput) -> Result<(), RenderError> {
    let lifetime = if output.projection.is_borrowed() {
        " The input remains readable and unwritten through every use of the result."
    } else {
        ""
    };
    writer.doc("", "///", &format!("Decodes the SCALE result of `{}`.\n\n# Safety\n\nThe non-null, nonempty input is readable and stable. The non-null destination is writable for one result.{lifetime}", output.source))?;
    let mirror = output.projection.mirror();
    let mut destination = Source::EMPTY;
    write_reference(&mut destination, &output.module, mirror.clone())?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(encoded: ",
        output.function
    ))?;
    writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
    writer.text(", output_value: ")?;
    export::write_pointer(writer, &destination)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(writer, &[" the caller lends the bytes and the writable result."])?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
    writer.doc("", "///", "Admits the destination and decodes the result.\n\n# Safety\n\nThe caller lends the bytes and writable result.")?;
    writer.text("unsafe fn decode_output(encoded: ")?;
    writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
    writer.text(", output_value: ")?;
    export::write_pointer(writer, &destination)?;
    writer.text(") -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    export::write_safety(writer, &[" the caller lends the bytes and the writable result."])?;
    writer.text("    unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[decode::export::DECODE, "read_layout"]))?;
    writer.text("(encoded, output_value, |input| ")?;
    let mut path = output.module.clone();
    path.push(String::from("decode"));
    writer.name(Reference { root: Root::Interface, path })?;
    writer.text("(input).map(")?;
    write_reference(writer, &output.module, mirror)?;
    writer.text("::from)) }\n}\n")
}

/// Names an item directly when it is declared in this module.
fn write_reference(
    writer: &mut Source,
    module: &[String],
    reference: Reference,
) -> Result<(), RenderError> {
    if reference.root == Root::Local
        && let Some((name, owner)) = reference.path.split_last()
        && owner == module
    {
        return writer.text(name);
    }
    writer.name(reference)
}

/// Documents the operation's namespace using its existing family.
fn describe(package: &mut Package, output: &ResultOutput) -> Result<(), RenderError> {
    match output.family {
        OperationKind::Storage => {
            storage::describe(package, &output.module, &output.namespace)?;
            package.module(&output.module)?.doc = format!("The storage entry `{}`.", output.source);
        }
        OperationKind::ViewFunction => {
            let family = output.module.get(..1).ok_or(RenderError::Malformed)?;
            let pallet = output.module.get(..2).ok_or(RenderError::Malformed)?;
            package.module(family)?.doc = String::from("View functions by pallet.");
            package.module(pallet)?.doc = format!("The view functions of `{}`.", output.namespace);
            package.module(&output.module)?.doc = format!("The view function `{}`.", output.source);
        }
        OperationKind::Call
        | OperationKind::Constant
        | OperationKind::CustomValue
        | OperationKind::Event
        | OperationKind::Extension
        | OperationKind::Extrinsic
        | OperationKind::PalletError
        | OperationKind::RuntimeApi => {
            runtime_input::document(package, &output.module, &output.namespace, &output.source)?
        }
    }
    Ok(())
}
