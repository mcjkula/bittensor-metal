//! Checked traversal of `BittensorMetalNodeSubtensorSystemSetStorageItemsInputItem`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSystemSetStorageItemsInputItem`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSystemSetStorageItemsInputItem` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type210::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type211::visit(
            (input).wrapping_add(crate::extrinsic::call::width(8, 16)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    Ok(())
}
