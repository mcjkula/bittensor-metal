//! Decoders for fixed SCALE results.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::registry::{TypeDef, TypeId};

use crate::growth;
use crate::header::Target;
use crate::header::layout::Scalar;
use crate::model::Model;
use crate::model::operation::{Operation, OperationKind};
use crate::names::{self, DefinitionKind, TypeName};
use crate::rust::decode::{self, optional};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts, Place};
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Source};
use crate::rust::{
    self, RenderError, export, member, operation, runtime_input, storage, structure,
};

/// The result of decoding an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputKind {
    /// The unit value.
    Unit,
    /// A fixed-width primitive.
    Scalar(Scalar),
    /// The fixed layout of a decoded value.
    Layout(usize),
    /// An optional fixed record or scalar.
    Optional(Element),
    /// An option whose payload is the empty tuple.
    OptionalUnit,
}

/// An operation and its fixed result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// The operation's module.
    module: Vec<String>,
    /// The upstream name of the operation.
    source: String,
    /// The namespace of the operation.
    namespace: String,
    /// The family of the operation.
    family: Family,
    /// The C export that reads the value.
    function: String,
    /// The form of a successfully decoded value.
    kind: OutputKind,
}

/// The operations whose result has a fixed decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Storage,
    RuntimeApi,
    ViewFunction,
}

impl Family {
    /// Returns the module of the operation within the family.
    fn module(self, operation: &Operation<'_>) -> Result<Vec<String>, RenderError> {
        match self {
            Self::Storage => operation::module_path(storage::STORAGE, operation),
            Self::RuntimeApi => runtime_input::module_path(operation),
            Self::ViewFunction => operation::module_path(operation::VIEW_FUNCTIONS, operation),
        }
    }
}

impl Output {
    /// Returns the form of the decoded result.
    pub const fn kind(&self) -> &OutputKind {
        &self.kind
    }

    /// Returns the C export function name.
    pub(crate) fn function(&self) -> &str {
        &self.function
    }

    /// Returns the C layout of the decoded value, when it has one.
    pub(crate) const fn layout(&self) -> Option<usize> {
        match self.kind {
            OutputKind::Layout(index) | OutputKind::Optional(Element::Layout(index)) => Some(index),
            OutputKind::Unit
            | OutputKind::Scalar(_)
            | OutputKind::Optional(Element::Scalar(_))
            | OutputKind::OptionalUnit => None,
        }
    }
}

/// Returns the results that decode to unit, a scalar or an admitted fixed layout.
pub fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
) -> Result<Vec<Output>, RenderError> {
    let mut outputs = Vec::new();
    // reason: the header target names the operations of the model in order.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let family = match operation.kind() {
            OperationKind::Storage => Family::Storage,
            OperationKind::RuntimeApi => Family::RuntimeApi,
            OperationKind::ViewFunction => Family::ViewFunction,
            OperationKind::Call
            | OperationKind::Constant
            | OperationKind::CustomValue
            | OperationKind::Event
            | OperationKind::Extension
            | OperationKind::Extrinsic
            | OperationKind::PalletError => continue,
        };
        let type_id = operation.output().ok_or(RenderError::Malformed)?;
        let decoder = names.output.as_ref().ok_or(RenderError::Malformed)?;
        let module = family.module(operation)?;
        let Some(kind) = output_kind(model, target, layouts, type_id, &module, &decoder.ty)? else {
            continue;
        };
        let output = Output {
            module,
            source: operation::source(operation),
            namespace: naming::text(operation.name.namespace),
            family,
            function: decoder.function.clone(),
            kind,
        };
        growth::push(&mut outputs, output, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(outputs)
}

/// Derives the kind of a supported output from the metadata and its C declaration.
fn output_kind(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
    type_id: TypeId,
    module: &[String],
    name: &str,
) -> Result<Option<OutputKind>, RenderError> {
    let ty = model.require(type_id).map_err(RenderError::Model)?;
    if optional::unit(model, target, type_id, name)? {
        return Ok(Some(OutputKind::OptionalUnit));
    }
    let Some(bytes) = ty.fixed_size else {
        return Ok(
            optional::element(model, target, layouts, type_id, name)?.map(OutputKind::Optional)
        );
    };
    if bytes == 0 {
        return Ok(Some(OutputKind::Unit));
    }
    if let TypeDef::Primitive(primitive) = ty.source.type_def
        && !ty.has_path()
        && let Some(scalar) = Scalar::of(primitive)
    {
        return Ok(Some(OutputKind::Scalar(scalar)));
    }
    let index = lower_layout(model, target, layouts, name, type_id, module, bytes)?;
    Ok(Some(OutputKind::Layout(index)))
}

/// Finds a named layout or declares its carrier in the operation's module.
pub(crate) fn lower_layout(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
    c_name: &str,
    type_id: TypeId,
    module: &[String],
    bytes: u32,
) -> Result<usize, RenderError> {
    if let Some(index) = layouts.index(c_name) {
        return Ok(index);
    }
    let declaration = target
        .fixed_types
        .iter()
        .find(|declaration| declaration.name == c_name)
        .ok_or(RenderError::Malformed)?;
    let position =
        c_name.strip_prefix(&target.runtime_name.type_prefix).ok_or(RenderError::Malformed)?;
    let request = TypeName { path: &[position.as_bytes()], kind: DefinitionKind::Composite };
    let name = names::rust_types(&[request])
        .map_err(RenderError::RustName)?
        .pop()
        .ok_or(RenderError::Malformed)?;
    let path = ItemPath { module: Vec::from(module), name };
    let place = Place {
        path,
        source: if module.first().is_some_and(|family| family == storage::STORAGE) {
            format!("the value of the storage entry `{}`", declaration.source)
        } else {
            format!("the result of `{}`", declaration.source)
        },
        c_name: String::from(c_name),
    };
    let members = member::carrier(model, type_id)?;
    layouts.declare(place, &declaration.fields, Some(bytes), &members)
}

/// Writes the native decoder of each fixed result.
pub fn write_interface(
    package: &mut Package,
    layouts: &Layouts,
    outputs: &[Output],
) -> Result<(), RenderError> {
    let mut optional_readers = BTreeSet::new();
    for output in outputs {
        document(package, output, "storage entry")?;
        if let OutputKind::Optional(Element::Layout(index)) = output.kind
            && optional_readers.insert(index)
        {
            optional::write_native(package, layouts, index)?;
        }
        let module = package.module(&output.module)?;
        let _: bool = module.locals.insert(String::from("decode"));
        write_decoder(&mut module.items, output, layouts)?;
    }
    Ok(())
}

/// Writes the operation's module docs in its native or C package.
fn document(
    package: &mut Package,
    output: &Output,
    storage_subject: &str,
) -> Result<(), RenderError> {
    match output.family {
        Family::Storage => {
            storage::describe(package, &output.module, &output.namespace)?;
            package.module(&output.module)?.doc =
                format!("The {storage_subject} `{}`.", output.source);
            Ok(())
        }
        Family::RuntimeApi => {
            runtime_input::document(package, &output.module, &output.namespace, &output.source)
        }
        Family::ViewFunction => {
            let family = output.module.get(..1).ok_or(RenderError::Malformed)?;
            let pallet = output.module.get(..2).ok_or(RenderError::Malformed)?;
            package.module(family)?.doc = String::from("View functions by pallet.");
            package.module(pallet)?.doc = format!("The view functions of `{}`.", output.namespace);
            package.module(&output.module)?.doc = format!("The view function `{}`.", output.source);
            Ok(())
        }
    }
}

/// Writes the complete-input decoder of one result.
fn write_decoder(
    writer: &mut Source,
    output: &Output,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    writer.doc("", "///", &format!("Decodes the entire encoded value of `{}`.", output.source))?;
    writer.text("pub fn decode(input: &[u8]) -> Result<")?;
    match output.kind {
        OutputKind::Unit => writer.name(Reference::new(Root::Local, &["fixed", "DecodedUnit"]))?,
        OutputKind::Scalar(scalar) => writer.text(layout::scalar_type(scalar))?,
        OutputKind::OptionalUnit => writer.text("Option<()>")?,
        OutputKind::Layout(index) => structure::write_name(writer, &output.module, layouts, index)?,
        OutputKind::Optional(Element::Layout(index)) => {
            writer.text("Option<")?;
            structure::write_name(writer, &output.module, layouts, index)?;
            writer.text(">")?;
        }
        OutputKind::Optional(Element::Scalar(scalar)) => {
            writer.line(format_args!("Option<{}>", layout::scalar_type(scalar)))?;
        }
    }
    writer.text(", ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    ")?;
    match output.kind {
        OutputKind::Unit => {
            writer.name(Reference::new(Root::Local, &["fixed", "unit"]))?;
            writer.text("(input)\n}\n\n")
        }
        OutputKind::Scalar(scalar) => {
            let mut reader = Source::EMPTY;
            decode::write_scalar(&mut reader, Root::Local, scalar)?;
            write_complete(writer, &reader)
        }
        OutputKind::Layout(index) => {
            let mut reader = Source::EMPTY;
            structure::write_name(&mut reader, &output.module, layouts, index)?;
            reader.text("::decode")?;
            write_complete(writer, &reader)
        }
        OutputKind::Optional(Element::Layout(index)) => {
            writer.name(optional::reader(layouts, index)?)?;
            writer.text("(input)\n}\n\n")
        }
        OutputKind::Optional(Element::Scalar(scalar)) => {
            let mut reader = Source::EMPTY;
            decode::write_scalar(&mut reader, Root::Local, scalar)?;
            optional::write_whole(writer, Some(&reader))
        }
        OutputKind::OptionalUnit => optional::write_whole(writer, None),
    }
}

/// Calls the whole-input decoder with the fixed reader.
fn write_complete(writer: &mut Source, reader: &Source) -> Result<(), RenderError> {
    writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
    writer.text("(input, ")?;
    writer.append(reader)?;
    writer.text(")\n}\n\n")
}

/// Writes the C export of each fixed result.
pub fn write_exports(
    package: &mut Package,
    layouts: &Layouts,
    outputs: &[Output],
) -> Result<(), RenderError> {
    for output in outputs {
        document(package, output, "C storage interface of")?;
        match &output.kind {
            OutputKind::Optional(element) => optional::write_mirror(package, layouts, element)?,
            OutputKind::Layout(index) => decode::padding::write(package, layouts, *index)?,
            OutputKind::Unit | OutputKind::Scalar(_) | OutputKind::OptionalUnit => {}
        }
        let module = package.module(&output.module)?;
        let _: bool = module.locals.insert(output.function.clone());
        write_function(&mut module.items, output, layouts)?;
    }
    Ok(())
}

/// Writes the C decoder of `output`.
fn write_function(
    writer: &mut Source,
    output: &Output,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let function = &output.function;
    let safety = if output.kind == OutputKind::Unit {
        ""
    } else {
        " A non-null `output_value` is valid for a write of one value."
    };
    let result = if output.family == Family::Storage { "stored value" } else { "result" };
    writer.doc("", "///", &format!("Decodes the {result} of `{}`.\n\n# Safety\n\nWhen `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable and remain unwritten throughout the call.{safety}", output.source))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {function}(encoded: "
    ))?;
    writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
    write_destination(writer, output, layouts)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(
        writer,
        &[" the caller guarantees the encoded bytes and each destination."],
    )?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    let uses_closure = matches!(output.kind, OutputKind::Optional(_) | OutputKind::OptionalUnit)
        || matches!(output.kind, OutputKind::Layout(index) if decode::padding::needed(layouts, index)?);
    if uses_closure {
        writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
        writer.doc("", "///", "Admits the destination and decodes the value.\n\n# Safety\n\nThe caller guarantees the encoded bytes and destination.")?;
        writer.text("unsafe fn decode_output(encoded: ")?;
        writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        write_destination(writer, output, layouts)?;
        writer.text(") -> Result<(), ")?;
        writer.name(export::status())?;
        writer.text("> {\n")?;
        export::write_safety(
            writer,
            &[" the caller guarantees the encoded bytes and destination."],
        )?;
        writer.text("    unsafe { ")?;
    } else {
        writer.text("(unsafe { ")?;
    }
    write_reader_call(writer, output, layouts)?;
    if uses_closure { writer.text(") }\n}\n") } else { writer.text(") })\n}\n") }
}

/// Writes the `decode::read_*` invocation and any C-mirror conversion closure.
fn write_reader_call(
    writer: &mut Source,
    output: &Output,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let reader = match output.kind {
        OutputKind::Unit => "read_unit",
        OutputKind::Scalar(_) => "read_scalar",
        OutputKind::Layout(_) | OutputKind::Optional(_) | OutputKind::OptionalUnit => "read_layout",
    };
    writer.name(Reference::new(Root::Local, &[decode::export::DECODE, reader]))?;
    if output.kind == OutputKind::Unit {
        writer.text("(encoded, ")?;
    } else {
        writer.text("(encoded, output_value, ")?;
    }
    let mut native = output.module.clone();
    native.push(String::from("decode"));
    let native = Reference { root: Root::Interface, path: native };
    match &output.kind {
        OutputKind::Optional(element) => {
            writer.text("|input| ")?;
            writer.name(native)?;
            writer.text("(input).map(")?;
            writer.name(optional::mirror(layouts, element)?)?;
            writer.text("::from)")
        }
        OutputKind::Layout(index) if decode::padding::needed(layouts, *index)? => {
            writer.text("|input| ")?;
            writer.name(native)?;
            writer.text("(input).map(")?;
            decode::padding::write_name(writer, &output.module, layouts, *index)?;
            writer.text("::from)")
        }
        OutputKind::OptionalUnit => {
            writer.text("|input| ")?;
            writer.name(native)?;
            writer.text("(input).map(|value| u8::from(value.is_some()))")
        }
        OutputKind::Layout(_) | OutputKind::Scalar(_) | OutputKind::Unit => writer.name(native),
    }
}

/// Writes the decoder's destination when it publishes a value.
fn write_destination(
    writer: &mut Source,
    output: &Output,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let mut ty = Source::EMPTY;
    match &output.kind {
        OutputKind::Unit => return Ok(()),
        OutputKind::Scalar(scalar) => ty.text(layout::scalar_type(*scalar))?,
        OutputKind::OptionalUnit => ty.text("u8")?,
        OutputKind::Layout(index) => {
            decode::padding::write_name(&mut ty, &output.module, layouts, *index)?;
        }
        OutputKind::Optional(element) => ty.name(optional::mirror(layouts, element)?)?,
    }
    writer.text(", output_value: ")?;
    export::write_pointer(writer, &ty)
}
