//! Checked traversal of `BittensorMetalNodeSubtensorEthereumTransactionEip2930AccessListItem`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorEthereumTransactionEip2930AccessListItem`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorEthereumTransactionEip2930AccessListItem` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type17::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type100::visit(
            (input).wrapping_add(crate::extrinsic::call::width(20, 24)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    Ok(())
}
