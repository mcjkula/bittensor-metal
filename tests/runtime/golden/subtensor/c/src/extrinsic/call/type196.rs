//! Checked traversal of `BittensorMetalNodeSubtensorSubtensorHashedDescriptor`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSubtensorHashedDescriptor`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSubtensorHashedDescriptor` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>(input)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type225::visit((input).wrapping_add(1), depth.enter(1)?, encoder)?;
    }
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes((input).wrapping_add(2), 32)?;
    }
    Ok(())
}
