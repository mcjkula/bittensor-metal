//! Checked traversal of `BittensorMetalNodeSubtensorPalletSubtensorPalletCall`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletSubtensorPalletCall`.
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
        0..=11 => crate::extrinsic::call::type45_selectors0::visit_payload_from_0(tag),
        36..=47 => crate::extrinsic::call::type45_selectors0::visit_payload_from_36(tag),
        48..=59 => crate::extrinsic::call::type45_selectors0::visit_payload_from_48(tag),
        60..=71 => crate::extrinsic::call::type45_selectors0::visit_payload_from_60(tag),
        72..=83 => crate::extrinsic::call::type45_selectors0::visit_payload_from_72(tag),
        84..=95 => crate::extrinsic::call::type45_selectors0::visit_payload_from_84(tag),
        96..=107 => crate::extrinsic::call::type45_selectors1::visit_payload_from_96(tag),
        108..=119 => crate::extrinsic::call::type45_selectors1::visit_payload_from_108(tag),
        120..=131 => crate::extrinsic::call::type45_selectors1::visit_payload_from_120(tag),
        132..=143 => crate::extrinsic::call::type45_selectors1::visit_payload_from_132(tag),
        144..=155 => crate::extrinsic::call::type45_selectors1::visit_payload_from_144(tag),
        156..=167 => crate::extrinsic::call::type45_selectors1::visit_payload_from_156(tag),
        168..=179 => crate::extrinsic::call::type45_selectors2::visit_payload_from_168(tag),
        _ => None,
    }
}
