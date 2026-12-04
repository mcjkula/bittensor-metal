//! Checked traversal of `BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type213::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type214::visit(
            (input).wrapping_add(crate::extrinsic::call::width(8, 16)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type215::visit(
            (input).wrapping_add(crate::extrinsic::call::width(16, 32)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type216::visit(
            (input).wrapping_add(crate::extrinsic::call::width(24, 48)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type217::visit(
            (input).wrapping_add(crate::extrinsic::call::width(32, 64)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type218::visit(
            (input).wrapping_add(crate::extrinsic::call::width(40, 80)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type219::visit(
            (input).wrapping_add(crate::extrinsic::call::width(48, 96)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type220::visit(
            (input).wrapping_add(crate::extrinsic::call::width(56, 112)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    Ok(())
}
