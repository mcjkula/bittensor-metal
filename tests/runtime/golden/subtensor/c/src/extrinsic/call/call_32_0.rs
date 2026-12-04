//! Checked C encoder for `BittensorMetalNodeSubtensorLimitOrdersExecuteOrdersArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorLimitOrdersExecuteOrdersArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(12, 24),
    crate::extrinsic::call::width(4, 8),
    [32, 0],
    &[
        Argument::new(0, visit_call_32_0_argument_0),
        Argument::new(crate::extrinsic::call::width(8, 16), visit_call_32_0_argument_1),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorLimitOrdersExecuteOrdersArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_32_0_argument_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type32::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorLimitOrdersExecuteOrdersArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_32_0_argument_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.boolean(input)?;
    }
    Ok(())
}
