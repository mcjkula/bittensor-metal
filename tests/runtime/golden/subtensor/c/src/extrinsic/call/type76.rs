//! Checked traversal of
//! `BittensorMetalNodeSubtensorEthereumTransactionEip7702AuthorizationListItem`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorEthereumTransactionEip7702AuthorizationListItem`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorEthereumTransactionEip7702AuthorizationListItem` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>(input)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type17::visit((input).wrapping_add(8), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type19::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type162::visit((input).wrapping_add(64), depth.enter(1)?, encoder)?;
    }
    Ok(())
}
