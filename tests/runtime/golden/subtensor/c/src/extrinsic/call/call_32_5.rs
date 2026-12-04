//! Checked C encoder for `BittensorMetalNodeSubtensorLimitOrdersAuthorizeOrderArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorLimitOrdersAuthorizeOrderArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(232, 248),
    8,
    [32, 5],
    &[Argument::new(0, visit_call_32_5_argument_0)],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorLimitOrdersAuthorizeOrderArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_32_5_argument_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type33::visit(input, depth, encoder)?;
    }
    Ok(())
}
