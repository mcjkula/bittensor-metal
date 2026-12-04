//! Checked traversal of `BittensorMetalNodeSubtensorPalletContractsPalletCall`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletContractsPalletCall`.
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
        unsafe { visit((input).wrapping_add(8), depth, encoder) }?;
    }
    Ok(())
}

/// Selects the payload for an admitted C variant tag.
fn visit_payload(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        0 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_0,
        )),
        1 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_1,
        )),
        2 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_2,
        )),
        3 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_3,
        )),
        4 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_4,
        )),
        5 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_5,
        )),
        6 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_6,
        )),
        7 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_7,
        )),
        8 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_8,
        )),
        9 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type61_payload0::visit_payload_9,
        )),
        _ => None,
    }
}
