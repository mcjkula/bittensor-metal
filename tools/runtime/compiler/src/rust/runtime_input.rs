//! The empty and fixed-width inputs of the runtime APIs.

use crate::growth;
use crate::header::Target;
use crate::model::Model;
use crate::model::operation::{Operation, OperationDefinition, Parameter};
use crate::names::Case;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{Layouts, Place};
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, export, member, structure};

/// The family module of the runtime APIs.
const RUNTIME_APIS: &str = "runtime_apis";

/// The inputs of one runtime API method, with their C export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeInput {
    /// The module of the method within both packages.
    module: Vec<String>,
    /// The upstream name of the API.
    api: String,
    /// The API and method name.
    source: String,
    /// The C export.
    c_function: String,
    /// The layout of the inputs, absent when their encoding is empty.
    layout: Option<usize>,
}

const _: () = assert!(size_of::<RuntimeInput>() == 112, "a module, three names and a layout");

impl RuntimeInput {
    /// Returns the frozen C export name of the encoder.
    pub(crate) fn c_function(&self) -> &str {
        &self.c_function
    }
}

/// Lowers the fixed inputs of runtime APIs in `model` using their declarations in `target`.
pub fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
) -> Result<Vec<RuntimeInput>, RenderError> {
    let mut inputs = Vec::new();
    // reason: the C target holds one set of names per model operation, in order.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let OperationDefinition::RuntimeApi { parameters, output: _ } = &operation.definition
        else {
            continue;
        };
        let Some(bytes) = fixed_bytes(model, parameters)? else { continue };
        let input = names.input.as_ref().ok_or(RenderError::Malformed)?;
        let module = module_path(operation)?;
        let api = naming::text(operation.name.namespace);
        let method = naming::text(operation.name.operation);
        let source = format!("{api}::{method}");
        let layout = if input.fields.is_empty() {
            if bytes != 0 {
                return Err(RenderError::Malformed);
            }
            None
        } else {
            let place = Place {
                path: ItemPath { module: module.clone(), name: String::from("Input") },
                source: format!("the inputs of `{source}`"),
                c_name: input.ty.clone(),
            };
            let members = member::parameters(model, parameters)?;
            Some(layouts.declare(place, &input.fields, Some(bytes), &members)?)
        };
        let item = RuntimeInput { module, api, source, c_function: input.function.clone(), layout };
        growth::push(&mut inputs, item, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(inputs)
}

/// Returns the size of the encoding if each parameter has a fixed size.
fn fixed_bytes(
    model: &Model<'_>,
    parameters: &[Parameter<'_>],
) -> Result<Option<u32>, RenderError> {
    let mut bytes: u32 = 0;
    for parameter in parameters {
        let ty = model.type_by_id(parameter.ty).ok_or(RenderError::Malformed)?;
        let Some(size) = ty.fixed_size else { return Ok(None) };
        bytes = bytes.checked_add(size).ok_or(RenderError::SizeOverflow)?;
    }
    Ok(Some(bytes))
}

/// Returns the module of the method under the module of its runtime API.
pub(crate) fn module_path(operation: &Operation<'_>) -> Result<Vec<String>, RenderError> {
    let mut api = naming::spell(operation.name.namespace, Case::Snake)?;
    if !api.ends_with("_api") {
        api.push_str("_api");
    }
    let api = naming::module_name(api.as_bytes())?;
    let method = naming::module_name(operation.name.operation)?;
    Ok(vec![String::from(RUNTIME_APIS), api, method])
}

/// Adds the layouts of the inputs to the roots of the interface package.
pub fn add_roots(inputs: &[RuntimeInput], roots: &mut Vec<usize>) -> Result<(), RenderError> {
    for index in inputs.iter().filter_map(|input| input.layout) {
        growth::push(roots, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(())
}

/// Writes the modules of the inputs in the interface package.
pub fn write_interface(package: &mut Package, inputs: &[RuntimeInput]) -> Result<(), RenderError> {
    for input in inputs {
        document(package, &input.module, &input.api, &input.source)?;
        if input.layout.is_none() {
            let module = package.module(&input.module)?;
            let _: bool = module.locals.insert(String::from("ENCODED_BYTES"));
            module.items.text(
                "/// The method takes no inputs and its encoding is empty.\npub const ENCODED_BYTES: usize = 0;\n",
            )?;
        }
    }
    Ok(())
}

/// Writes the C exports of the inputs.
pub fn write_exports(
    package: &mut Package,
    layouts: &Layouts,
    inputs: &[RuntimeInput],
) -> Result<(), RenderError> {
    for input in inputs {
        document(package, &input.module, &input.api, &input.source)?;
        let module = package.module(&input.module)?;
        let _: bool = module.locals.insert(input.c_function.clone());
        let writer = &mut module.items;
        signature(writer, layouts, input)?;
        export::write_safety(
            writer,
            &[" the caller guarantees all pointers under the function contract."],
        )?;
        writer.text("    ")?;
        writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
        if input.layout.is_some() {
            writer.text("(unsafe { encode_inputs(inputs, output, output_written) })\n}\n\n")?;
        } else {
            writer.text("(unsafe { encode_inputs(output, output_written) })\n}\n\n")?;
        }
        helper_signature(writer, layouts, input)?;
        if input.layout.is_some() {
            export::write_aligned_admission(writer, "inputs")?;
        }
        export::write_admission(writer, "output_written")?;
        ranges(writer, input)?;
        match input.layout {
            Some(index) => encode(writer, layouts, index)?,
            None => {
                let mut path = input.module.clone();
                path.push(String::from("ENCODED_BYTES"));
                writer.text("    let required = ")?;
                writer.name(Reference { root: Root::Interface, path })?;
                writer.text(";\n    let result: Result<(), Status> = Ok(());\n")?;
            }
        }
        export::write_safety(
            writer,
            &[" the slot is admitted and the caller guarantees the write."],
        )?;
        writer.text("    unsafe { output_written.write_unaligned(required) };\n    result\n}\n")?;
    }
    Ok(())
}

/// Writes the docs of the modules to which an input belongs.
pub(crate) fn document(
    package: &mut Package,
    module: &[String],
    api: &str,
    source: &str,
) -> Result<(), RenderError> {
    let family = module.get(..1).ok_or(RenderError::Malformed)?;
    package.module(family)?.doc = String::from("The runtime API methods, by API.");
    let api_module = module.get(..2).ok_or(RenderError::Malformed)?;
    package.module(api_module)?.doc = format!("The runtime API `{api}`.");
    package.module(module)?.doc = format!("The runtime API method `{source}`.");
    Ok(())
}

/// Writes the export's signature with the admitted C inputs, output and length destination.
fn signature(
    writer: &mut Source,
    layouts: &Layouts,
    input: &RuntimeInput,
) -> Result<(), RenderError> {
    let input_safety = if input.layout.is_some() {
        "`inputs`, when admitted, is valid for a read of one [`Input`]. "
    } else {
        ""
    };
    writer.doc("", "///", &format!(
        "Encodes the inputs of `{}`. Reports the required length on success or insufficient capacity.\n\n# Safety\n\n{input_safety}`output`, when admitted, is valid for writes of its length. `output_written`, when admitted, is valid for a write of one `usize`. Nothing else accesses the outputs or writes the inputs during the call.",
        input.source
    ))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(\n",
        input.c_function
    ))?;
    write_parameters(writer, layouts, input)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")
}

/// Writes the private helper signature for one runtime API input export.
fn helper_signature(
    writer: &mut Source,
    layouts: &Layouts,
    input: &RuntimeInput,
) -> Result<(), RenderError> {
    writer.doc(
        "",
        "///",
        "Admits the pointers and encodes the inputs.\n\n# Safety\n\nThe caller guarantees all pointers under the export contract.",
    )?;
    writer.text("unsafe fn encode_inputs(\n")?;
    write_parameters(writer, layouts, input)?;
    writer.text(") -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")
}

/// Writes the common parameters of a runtime API input export and its helper.
fn write_parameters(
    writer: &mut Source,
    layouts: &Layouts,
    input: &RuntimeInput,
) -> Result<(), RenderError> {
    if let Some(index) = input.layout {
        let mut ty = Source::EMPTY;
        ty.name(export::interface(structure::reference(layouts, index)?))?;
        writer.text("    inputs: ")?;
        export::write_pointer(writer, &ty)?;
        writer.text(",\n")?;
    }
    writer.text("    output: ")?;
    writer.name(Reference::new(Root::CInterface, &["slice", "MutSlice"]))?;
    writer.text(",\n    output_written: ")?;
    let mut ty = Source::EMPTY;
    ty.text("usize")?;
    export::write_pointer(writer, &ty)?;
    writer.text(",\n")
}

/// Writes the range admission, using the full capacity of `output`.
fn ranges(writer: &mut Source, input: &RuntimeInput) -> Result<(), RenderError> {
    if input.layout.is_some() {
        writer.text("    let separated = ")?;
    } else {
        writer.text("    let _: ")?;
        writer.name(Reference::new(Root::CInterface, &["range", "Separated"]))?;
        writer.text(" = ")?;
    }
    writer.name(Reference::new(Root::CInterface, &["range"]))?;
    writer.text("::admit([output.extent(), ")?;
    writer.name(Reference::new(Root::CInterface, &["range", "Extent"]))?;
    writer.text("::pointee(Some(output_written))], ")?;
    if input.layout.is_some() {
        writer.text("[Extent::pointee(Some(inputs))]).map_err(Status::ranges)?;\n")
    } else {
        writer.text("[]).map_err(Status::ranges)?;\n")
    }
}

/// Writes one invocation of the layout's encoder, mapping its errors to the frozen statuses.
fn encode(writer: &mut Source, layouts: &Layouts, index: usize) -> Result<(), RenderError> {
    export::write_safety(
        writer,
        &[" the pointer is admitted, and the caller guarantees the read."],
    )?;
    writer.text("    let inputs = unsafe { inputs.read() };\n")?;
    writer.text("    let required = Input::ENCODED_BYTES;\n")?;
    let error = Reference::new(Root::Scale, &["output", "EncodeError"]);
    if layouts.get(index)?.checked {
        let checked_error = Reference::new(Root::Interface, &["check", "CheckedEncodeError"]);
        writer.text(
            "    let mut staged = [0; Input::ENCODED_BYTES];\n    match inputs.encode_into(&mut staged) {\n        Ok(_) => {}\n        Err(",
        )?;
        writer.name(checked_error.clone())?;
        writer.text("::Bool | ")?;
        writer.name(checked_error.clone())?;
        writer.text("::Char) => return Err(Status::RuntimeEncodeMismatch),\n        Err(")?;
        writer.name(checked_error)?;
        writer.text("::Output(")?;
        writer.name(error)?;
        writer.text(
            "::OutputTooSmall)) => return Err(Status::OutputTooSmall),\n    }\n    let result = if output.len < required {\n        Err(Status::OutputTooSmall)\n    } else {\n",
        )?;
        export::write_safety(
            writer,
            &[" the output is separated from every input and the caller guarantees the write."],
        )?;
        writer.text(
            "        let target = unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;\n        match target.first_chunk_mut::<{ Input::ENCODED_BYTES }>() {\n            Some(slot) => {\n                *slot = staged;\n                Ok(())\n            }\n            None => Err(Status::OutputTooSmall),\n        }\n    };\n",
        )
    } else {
        writer.text(
            "    let result = if output.len < required {\n        Err(Status::OutputTooSmall)\n    } else {\n",
        )?;
        export::write_safety(
            writer,
            &[" the output is separated from every input and the caller guarantees the write."],
        )?;
        writer.text(
            "        let target = unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;\n        match inputs.encode_into(target) {\n            Ok(_) => Ok(()),\n            Err(",
        )?;
        writer.name(error)?;
        writer.text("::OutputTooSmall) => Err(Status::OutputTooSmall),\n        }\n    };\n")
    }
}
