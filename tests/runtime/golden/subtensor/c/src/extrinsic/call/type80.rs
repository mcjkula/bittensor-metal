//! Checked traversal of `BittensorMetalNodeSubtensorPalletDrandTypesBeaconConfiguration`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletDrandTypesBeaconConfiguration`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorPalletDrandTypesBeaconConfiguration` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type164::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>((input).wrapping_add(crate::extrinsic::call::width(8, 16)))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>((input).wrapping_add(crate::extrinsic::call::width(12, 20)))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type86::visit(
            (input).wrapping_add(crate::extrinsic::call::width(16, 24)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type86::visit(
            (input).wrapping_add(crate::extrinsic::call::width(24, 40)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type86::visit(
            (input).wrapping_add(crate::extrinsic::call::width(32, 56)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type165::visit(
            (input).wrapping_add(crate::extrinsic::call::width(40, 72)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    Ok(())
}
