//! Checked C encoder for
//! `BittensorMetalNodeSubtensorConvertTransactionRuntimeApiConvertTransactionInput`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorConvertTransactionRuntimeApiConvertTransactionInput`.
pub(crate) const ENCODER: Standalone<0> = Standalone::new(
    crate::extrinsic::call::width(296, 320),
    8,
    [],
    &[Argument::new(0, visit_input_1095_field_0)],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorConvertTransactionRuntimeApiConvertTransactionInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1095_field_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type16::visit(input, depth, encoder)?;
    }
    Ok(())
}
