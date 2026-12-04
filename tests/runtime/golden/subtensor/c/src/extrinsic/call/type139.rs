//! Checked traversal of
//! `BittensorMetalNodeSubtensorPalletSubtensorPalletBasketTradePriceReference`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletSubtensorPalletBasketTradePriceReference`.
///
/// # Safety
///
/// The caller initializes the variant tag and selected payload and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    // SAFETY: the caller initializes the variant tag.
    let tag = unsafe { crate::extrinsic::call::read::<u8>(input) };
    let _ = depth;
    match tag {
        0..=1 => encoder.bytes(&[tag]),
        _ => Err(EncodeError::InvalidValue),
    }
}
