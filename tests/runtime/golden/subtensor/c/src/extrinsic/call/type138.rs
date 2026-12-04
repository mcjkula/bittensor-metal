//! Checked traversal of
//! `BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2SplitInput`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2SplitInput`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2SplitInput` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type192::visit(input, depth.enter(1)?, encoder)?;
    }
    Ok(())
}
