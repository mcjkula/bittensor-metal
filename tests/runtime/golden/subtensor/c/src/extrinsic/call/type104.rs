//! Checked traversal of
//! `BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsValuesListInput`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsValuesListInput`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsValuesListInput` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    {
        // SAFETY: the caller initializes the sequence carrier and lends its elements.
        let (values, count) = unsafe {
            encoder.sequence(
                input,
                crate::extrinsic::call::width(8, 16),
                crate::extrinsic::call::width(4, 8),
            )
        }?;
        if count != 0 {
            let _: Depth = depth.enter(1)?;
        }
        for index in 0..count {
            let item =
                values.wrapping_add(index.saturating_mul(crate::extrinsic::call::width(8, 16)));
            // SAFETY: the caller initializes the selected C field and lends its pointees.
            unsafe {
                crate::extrinsic::call::type183::visit(item, depth.enter(1)?, encoder)?;
            }
        }
    }
    Ok(())
}
