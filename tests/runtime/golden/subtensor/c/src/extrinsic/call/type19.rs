//! Checked traversal of `BittensorMetalNodeSubtensorPrimitiveTypesU256`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPrimitiveTypesU256`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorPrimitiveTypesU256` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    let _: Depth = depth.enter(2)?;
    let count_2: usize = 4;
    for index_2 in 0..count_2 {
        let item_2 = (input).wrapping_add(index_2.saturating_mul(8));
        // SAFETY: the caller initializes the selected C field and lends its pointees.
        unsafe {
            encoder.scalar::<u64>(item_2)?;
        }
    }
    Ok(())
}
