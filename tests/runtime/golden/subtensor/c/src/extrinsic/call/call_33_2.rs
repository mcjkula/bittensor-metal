//! Checked C encoder for `BittensorMetalNodeSubtensorHashedAccountsRegisterDerivedArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorHashedAccountsRegisterDerivedArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(56, 72),
    crate::extrinsic::call::width(4, 8),
    [33, 2],
    &[Argument::new(0, visit_call_33_2_argument_0)],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorHashedAccountsRegisterDerivedArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_33_2_argument_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type34::visit(input, depth, encoder)?;
    }
    Ok(())
}
