//! Standalone call exports using the same checked C traversal as signed extrinsics.

use metadata::depth::{self, Depth};

use crate::header::layout::{Field, FieldType};
use crate::rust::dynamic::{self, Dynamic, InputKind, InputRoot};
use crate::rust::extrinsic::encode::Encoder;
use crate::rust::source::Package;
use crate::rust::{RenderError, export};

mod text;

/// Writes the descriptors and payload walkers of the standalone calls.
pub(crate) fn write(encoder: &mut Encoder<'_, '_>, dynamic: &Dynamic) -> Result<(), RenderError> {
    if !has_calls(dynamic) {
        return Ok(());
    }
    for operation in &dynamic.operations {
        let (InputRoot::CheckedCall(index), InputKind::Call(indices)) =
            (operation.root, &operation.kind)
        else {
            continue;
        };
        let [pallet, call] = *indices;
        write_input(
            encoder,
            index,
            &dynamic::checked_call_name(*indices),
            &format!("call_{pallet}_{call}_argument"),
            indices,
        )?;
    }
    Ok(())
}

/// Writes one descriptor and the walkers of its C input fields.
pub(crate) fn write_input(
    encoder: &mut Encoder<'_, '_>,
    index: usize,
    module: &str,
    field_stem: &str,
    prefix: &[u8],
) -> Result<(), RenderError> {
    let model = encoder.model.operations.get(index).ok_or(RenderError::Malformed)?;
    let input = encoder
        .declarations
        .target()
        .operations
        .get(index)
        .and_then(|names| names.input.as_ref())
        .ok_or(RenderError::Malformed)?;
    let ids = model.input_parameters().map_err(RenderError::Model)?;
    let [narrow, wide] = [dynamic::NARROW_POINTER, dynamic::WIDE_POINTER]
        .map(|width| encoder.declarations.fields(&input.fields, width));
    let (narrow, wide) = (narrow?, wide?);
    encoder.output.text("use crate::extrinsic::call::standalone::{Argument, Standalone};\nuse crate::extrinsic::call::{Depth, EncodeError, Encoder};\n\n")?;
    let bytes = Encoder::choose([narrow.bytes, wide.bytes]);
    let alignment = Encoder::choose([narrow.align, wide.align]);
    let prefix_len = prefix.len();
    encoder.output.line(format_args!(
        "/// The checked encoder for `{}`.\npub(crate) const ENCODER: Standalone<{prefix_len}> = Standalone::new(\n\
         {bytes}, {alignment}, {prefix:?}, &[\n",
        input.ty,
    ))?;
    let offsets = encoder.declarations.offsets(&input.fields)?;
    // reason: the offsets are computed from these exact header fields.
    let mut fields = input.fields.iter().zip(offsets);
    let empty = Field {
        name: String::new(),
        ty: FieldType::Fields(Vec::new()),
        array_len: None,
        source: None,
    };
    let mut visits = Vec::new();
    for (number, parameter) in ids.iter().enumerate() {
        let fixed = encoder.model.require(parameter.ty).map_err(RenderError::Model)?.fixed_size;
        let (field, offset) = if fixed == Some(0) {
            (&empty, [0, 0])
        } else {
            fields.next().ok_or(RenderError::Malformed)?
        };
        let offset = Encoder::choose(offset);
        let visit = format!("visit_{field_stem}_{number}");
        encoder.output.line(format_args!("Argument::new({offset}, {visit}),\n"))?;
        crate::growth::push(&mut visits, (visit, parameter.ty, field), crate::rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    if fields.next().is_some() {
        return Err(RenderError::Malformed);
    }
    encoder.output.text("],\n);\n\n")?;
    for (visit, id, field) in visits {
        encoder.output.line(format_args!(
            "/// Visits a C argument of `{}`.\n///\n/// # Safety\n///\n\
             /// The caller initializes the C argument and lends all referenced objects.\n\
             unsafe fn {visit}(input: *const u8, depth: Depth, encoder: &mut Encoder<'_>) -> Result<(), EncodeError> {{\n\
             let _ = (input, depth, &encoder);\n",
            input.ty,
        ))?;
        encoder.visit(id, field, "input", Depth::ROOT)?;
        encoder.output.text("    Ok(())\n}\n\n")?;
    }
    encoder.finish(String::from(module), format!("Checked C encoder for `{}`.", input.ty))
}

/// Writes the shared C entry point of the checked calls when at least one is present.
pub(crate) fn support(package: &mut Package, dynamic: &Dynamic) -> Result<(), RenderError> {
    if !has_calls(dynamic) {
        return Ok(());
    }
    let module = package.module(&[
        String::from("extrinsic"),
        String::from("call"),
        String::from("standalone"),
    ])?;
    module.doc = String::from("C admission and publication for standalone checked call encoders.");
    module.items.text(
        &text::C_ENTRY
            .replace("SOUNDNESS:", export::SAFETY_TAG)
            .replace("@ROOT_DEPTH@", &format!("{}", depth::MAX_TYPE_NESTING)),
    )?;
    module.items.text(text::DESCRIPTOR)
}

/// Returns whether any C export uses this checked standalone path.
fn has_calls(dynamic: &Dynamic) -> bool {
    dynamic.operations.iter().any(|operation| {
        matches!(operation.root, InputRoot::CheckedCall(_) | InputRoot::CheckedInput(_))
    })
}
