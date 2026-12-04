//! Checked traversal of `BittensorMetalNodeSubtensorSpCoreVoid`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorSpCoreVoid`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorSpCoreVoid` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, encoder);
    Err(EncodeError::InvalidValue)
}
