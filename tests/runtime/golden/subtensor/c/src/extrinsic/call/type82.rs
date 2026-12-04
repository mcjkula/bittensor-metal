//! Checked traversal of `BittensorMetalNodeSubtensorPalletLimitOrdersOrder`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletLimitOrdersOrder`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorPalletLimitOrdersOrder` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit((input).wrapping_add(64), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type167::visit((input).wrapping_add(66), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(72))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(80))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(88))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type168::visit((input).wrapping_add(96), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit((input).wrapping_add(100), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type169::visit(
            (input).wrapping_add(crate::extrinsic::call::width(132, 136)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type170::visit(
            (input).wrapping_add(crate::extrinsic::call::width(144, 160)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(crate::extrinsic::call::width(152, 168)))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.boolean((input).wrapping_add(crate::extrinsic::call::width(160, 176)))?;
    }
    Ok(())
}
