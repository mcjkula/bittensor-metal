//! Checked C encoder for
//! `BittensorMetalNodeSubtensorGrandpaApiSubmitReportEquivocationUnsignedExtrinsicInput`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorGrandpaApiSubmitReportEquivocationUnsignedExtrinsicInput`.
pub(crate) const ENCODER: Standalone<0> = Standalone::new(
    crate::extrinsic::call::width(264, 272),
    8,
    [],
    &[Argument::new(0, visit_input_1066_field_0), Argument::new(256, visit_input_1066_field_1)],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorGrandpaApiSubmitReportEquivocationUnsignedExtrinsicInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1066_field_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type1::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorGrandpaApiSubmitReportEquivocationUnsignedExtrinsicInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1066_field_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type38::visit(input, depth, encoder)?;
    }
    Ok(())
}
