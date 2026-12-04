//! Checked C encoder for `BittensorMetalNodeSubtensorDrandSetBeaconConfigArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorDrandSetBeaconConfigArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(156, 208),
    crate::extrinsic::call::width(4, 8),
    [26, 1],
    &[
        Argument::new(0, visit_call_26_1_argument_0),
        Argument::new(crate::extrinsic::call::width(88, 136), visit_call_26_1_argument_1),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorDrandSetBeaconConfigArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_26_1_argument_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type26::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorDrandSetBeaconConfigArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_26_1_argument_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type25::visit(input, depth, encoder)?;
    }
    Ok(())
}
