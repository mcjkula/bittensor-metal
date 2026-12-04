//! Selected payloads of `BittensorMetalNodeSubtensorPalletSubtensorPalletCall`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_12(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type108::visit((input).wrapping_add(40), depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_13(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>((input).wrapping_add(4))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes((input).wrapping_add(8), 16)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u16>((input).wrapping_add(24))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(26))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(27))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(28))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(29))?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_14(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>((input).wrapping_add(4))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes((input).wrapping_add(8), 16)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u16>((input).wrapping_add(24))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(26))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(27))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(28))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(29))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_15(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>((input).wrapping_add(4))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes((input).wrapping_add(8), 16)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u16>((input).wrapping_add(24))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>((input).wrapping_add(26))?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_16(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(8))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(16))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(24), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(
            (input).wrapping_add(crate::extrinsic::call::width(32, 40)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(
            (input).wrapping_add(crate::extrinsic::call::width(64, 72)),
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
pub(crate) unsafe fn visit_payload_17(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_18(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit((input).wrapping_add(2), depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_19(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(8))?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u64>((input).wrapping_add(16))?;
    }
    let _: Depth = depth.enter(2)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes((input).wrapping_add(24), 32)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit((input).wrapping_add(56), depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_20(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type109::visit((input).wrapping_add(64), depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_21(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type109::visit((input).wrapping_add(64), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.boolean((input).wrapping_add(68))?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_22(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type15::visit((input).wrapping_add(64), depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_23(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type14::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type11::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type107::visit((input).wrapping_add(34), depth.enter(1)?, encoder)?;
    }
    Ok(())
}
