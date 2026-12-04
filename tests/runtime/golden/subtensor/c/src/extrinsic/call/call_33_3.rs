//! Checked C encoder for
//! `BittensorMetalNodeSubtensorHashedAccountsRegisterDerivedSponsoredArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorHashedAccountsRegisterDerivedSponsoredArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(88, 104),
    crate::extrinsic::call::width(4, 8),
    [33, 3],
    &[
        Argument::new(0, visit_call_33_3_argument_0),
        Argument::new(crate::extrinsic::call::width(56, 72), visit_call_33_3_argument_1),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorHashedAccountsRegisterDerivedSponsoredArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_33_3_argument_0(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorHashedAccountsRegisterDerivedSponsoredArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_33_3_argument_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth, encoder)?;
    }
    Ok(())
}
