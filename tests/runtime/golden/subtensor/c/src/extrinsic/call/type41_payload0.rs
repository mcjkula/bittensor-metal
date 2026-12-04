//! Selected payloads of `BittensorMetalNodeSubtensorFrameSystemPalletCall`.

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
        crate::extrinsic::call::type18::visit(input, depth.enter(1)?, encoder)?;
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
        encoder.scalar::<u64>(input)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_2(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type91::visit(input, depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_3(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type92::visit(input, depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_4(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>((input).wrapping_add(crate::extrinsic::call::width(8, 16)))?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_5(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type23::visit(input, depth.enter(1)?, encoder)?;
    }
    Ok(())
}
