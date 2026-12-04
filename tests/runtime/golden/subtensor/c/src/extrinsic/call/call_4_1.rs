//! Checked C encoder for
//! `BittensorMetalNodeSubtensorGrandpaReportEquivocationUnsignedArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorGrandpaReportEquivocationUnsignedArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    264,
    8,
    [4, 1],
    &[Argument::new(0, visit_call_4_1_argument_0), Argument::new(256, visit_call_4_1_argument_1)],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorGrandpaReportEquivocationUnsignedArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_4_1_argument_0(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorGrandpaReportEquivocationUnsignedArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_4_1_argument_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.indirect(input, 1, depth, crate::extrinsic::call::type2::visit)?;
    }
    Ok(())
}
