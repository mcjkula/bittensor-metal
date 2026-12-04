//! Selected payloads of `BittensorMetalNodeSubtensorPalletGrandpaPalletCall`.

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
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type1::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.indirect(
            (input).wrapping_add(256),
            1,
            depth.enter(1)?,
            crate::extrinsic::call::type2::visit,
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
        encoder.scalar::<u32>(input)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>((input).wrapping_add(4))?;
    }
    Ok(())
}
