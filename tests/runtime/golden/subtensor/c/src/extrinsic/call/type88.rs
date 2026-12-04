//! Checked traversal of `BittensorMetalNodeSubtensorSpRuntimeGenericHeaderHeader`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSpRuntimeGenericHeaderHeader`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSpRuntimeGenericHeaderHeader` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type23::visit(input, depth.enter(1)?, encoder)?;
    }
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder
            .compact(u128::from(crate::extrinsic::call::read::<u32>((input).wrapping_add(32))))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type23::visit((input).wrapping_add(36), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type23::visit((input).wrapping_add(68), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type175::visit(
            (input).wrapping_add(crate::extrinsic::call::width(100, 104)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    Ok(())
}
