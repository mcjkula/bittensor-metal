//! Selected payloads of `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes(input, 4)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type90::visit(
            (input).wrapping_add(crate::extrinsic::call::width(4, 8)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type90::visit(input, depth.enter(1)?, encoder)?;
    }
    Ok(())
}
