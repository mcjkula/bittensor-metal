//! Checked traversal of
//! `BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyLegsInputItemsItem`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyLegsInputItemsItem`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyLegsInputItemsItem` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit((input).wrapping_add(2), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type108::visit((input).wrapping_add(8), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(16))?;
    }
    Ok(())
}
