//! Checked C encoder for `BittensorMetalNodeSubtensorBlockBuilderCheckInherentsInput`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorBlockBuilderCheckInherentsInput`.
pub(crate) const ENCODER: Standalone<0> = Standalone::new(
    crate::extrinsic::call::width(124, 152),
    crate::extrinsic::call::width(4, 8),
    [],
    &[
        Argument::new(0, visit_input_1055_field_0),
        Argument::new(crate::extrinsic::call::width(116, 136), visit_input_1055_field_1),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorBlockBuilderCheckInherentsInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1055_field_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type37::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorBlockBuilderCheckInherentsInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1055_field_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type36::visit(input, depth, encoder)?;
    }
    Ok(())
}
