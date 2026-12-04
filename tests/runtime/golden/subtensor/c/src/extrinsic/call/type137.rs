//! Checked traversal of `BittensorMetalNodeSubtensorSubstrateFixedFixedU128`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSubstrateFixedFixedU128`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSubstrateFixedFixedU128` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes(input, 16)?;
    }
    Ok(())
}
