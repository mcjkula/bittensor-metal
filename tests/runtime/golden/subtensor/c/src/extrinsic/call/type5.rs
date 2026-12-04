//! Checked traversal of `BittensorMetalNodeSubtensorSpWeightsWeightV2Weight`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSpWeightsWeightV2Weight`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSpWeightsWeightV2Weight` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.compact(u128::from(crate::extrinsic::call::read::<u64>(input)))?;
    }
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder
            .compact(u128::from(crate::extrinsic::call::read::<u64>((input).wrapping_add(8))))?;
    }
    Ok(())
}
