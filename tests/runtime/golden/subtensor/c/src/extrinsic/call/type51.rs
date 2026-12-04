//! Checked traversal of `BittensorMetalNodeSubtensorPalletSubtensorProxyPalletCall`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletSubtensorProxyPalletCall`.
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
    let payload = visit_payload(tag).ok_or(EncodeError::InvalidValue)?;
    encoder.bytes(&[tag])?;
    if let crate::extrinsic::call::Payload::Fields(visit) = payload {
        // SAFETY: the caller initializes the selected variant, including every reference.
        unsafe {
            visit((input).wrapping_add(crate::extrinsic::call::width(4, 8)), depth, encoder)
        }?;
    }
    Ok(())
}

/// Selects the payload for an admitted C variant tag.
fn visit_payload(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        0 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type51_payload0::visit_payload_0,
        )),
        1..=2 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type51_payload0::visit_payload_1,
        )),
        3 | 10 => Some(crate::extrinsic::call::Payload::Empty),
        4 | 12..=13 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type51_payload0::visit_payload_3,
        )),
        5 | 14 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type51_payload0::visit_payload_4,
        )),
        6..=8 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type51_payload0::visit_payload_5,
        )),
        9 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type51_payload0::visit_payload_6,
        )),
        11 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type51_payload0::visit_payload_7,
        )),
        _ => None,
    }
}
