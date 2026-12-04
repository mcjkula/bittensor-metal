//! Checked traversal of
//! `BittensorMetalNodeSubtensorSubtensorModuleCommitCrv3MechanismWeightsCommitInputItems`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSubtensorModuleCommitCrv3MechanismWeightsCommitInputItems`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSubtensorModuleCommitCrv3MechanismWeightsCommitInputItems` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    {
        // SAFETY: the caller initializes the sequence carrier and lends its elements.
        let (values, count) = unsafe { encoder.sequence(input, 1, 1) }?;
        if count != 0 {
            let _: Depth = depth.enter(1)?;
        }
        // SAFETY: the caller initializes the selected C field and lends its pointees.
        unsafe {
            encoder.raw_bytes(values, count)?;
        }
    }
    Ok(())
}
