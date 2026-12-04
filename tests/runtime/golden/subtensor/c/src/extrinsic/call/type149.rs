//! Checked traversal of `BittensorMetalNodeSubtensorFinalityGrandpaEquivocation`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorFinalityGrandpaEquivocation`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorFinalityGrandpaEquivocation` and lends all referenced objects.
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
        crate::extrinsic::call::type150::visit((input).wrapping_add(8), depth.enter(1)?, encoder)?;
    }
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type198::visit((input).wrapping_add(40), depth.enter(2)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type152::visit(
            ((input).wrapping_add(40)).wrapping_add(36),
            depth.enter(2)?,
            encoder,
        )?;
    }
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type198::visit(
            (input).wrapping_add(140),
            depth.enter(2)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type152::visit(
            ((input).wrapping_add(140)).wrapping_add(36),
            depth.enter(2)?,
            encoder,
        )?;
    }
    Ok(())
}
