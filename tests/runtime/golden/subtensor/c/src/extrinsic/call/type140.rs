//! Checked traversal of `BittensorMetalNodeSubtensorEvmSetWhitelistNewInput`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorEvmSetWhitelistNewInput`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorEvmSetWhitelistNewInput` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    {
        // SAFETY: the caller initializes the sequence carrier and lends its elements.
        let (values, count) = unsafe { encoder.sequence(input, 20, 1) }?;
        if count != 0 {
            let _: Depth = depth.enter(1)?;
        }
        for index in 0..count {
            let item = values.wrapping_add(index.saturating_mul(20));
            // SAFETY: the caller initializes the selected C field and lends its pointees.
            unsafe {
                crate::extrinsic::call::type17::visit(item, depth.enter(1)?, encoder)?;
            }
        }
    }
    Ok(())
}
