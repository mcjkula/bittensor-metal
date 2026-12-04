//! Checked traversal of `BittensorMetalNodeSubtensorSpConsensusAuraSr25519AppSr25519Public`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSpConsensusAuraSr25519AppSr25519Public`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSpConsensusAuraSr25519AppSr25519Public` and lends all referenced objects.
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
        encoder.raw_bytes(input, 32)?;
    }
    Ok(())
}
