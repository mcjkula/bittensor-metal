//! Selected payloads of `BittensorMetalNodeSubtensorPalletContractsPalletCall`.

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
        crate::extrinsic::call::type6::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type27::visit((input).wrapping_add(40), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type93::visit((input).wrapping_add(48), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type144::visit((input).wrapping_add(56), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(72), depth.enter(1)?, encoder)?;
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
        crate::extrinsic::call::type27::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type93::visit((input).wrapping_add(8), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type144::visit((input).wrapping_add(16), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type111::visit(
            (input).wrapping_add(crate::extrinsic::call::width(40, 48)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type112::visit(
            (input).wrapping_add(crate::extrinsic::call::width(48, 64)),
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
pub(crate) unsafe fn visit_payload_2(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type27::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type93::visit((input).wrapping_add(8), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type144::visit((input).wrapping_add(16), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type23::visit((input).wrapping_add(32), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(64), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type111::visit(
            (input).wrapping_add(crate::extrinsic::call::width(72, 80)),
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
pub(crate) unsafe fn visit_payload_3(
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
        crate::extrinsic::call::type144::visit(
            (input).wrapping_add(crate::extrinsic::call::width(8, 16)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type145::visit(
            (input).wrapping_add(crate::extrinsic::call::width(24, 32)),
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
pub(crate) unsafe fn visit_payload_4(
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
        crate::extrinsic::call::type6::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type23::visit(
            (input).wrapping_add(crate::extrinsic::call::width(36, 40)),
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
pub(crate) unsafe fn visit_payload_6(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type6::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type27::visit((input).wrapping_add(40), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type5::visit((input).wrapping_add(48), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type144::visit((input).wrapping_add(64), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(80), depth.enter(1)?, encoder)?;
    }
    Ok(())
}

/// Visits the payload for the selected tag.
///
/// # Safety
///
/// The caller initializes the selected payload and lends all referenced objects.
pub(crate) unsafe fn visit_payload_7(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type27::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type5::visit((input).wrapping_add(8), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type144::visit((input).wrapping_add(24), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(40), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type111::visit(
            (input).wrapping_add(crate::extrinsic::call::width(48, 56)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type112::visit(
            (input).wrapping_add(crate::extrinsic::call::width(56, 72)),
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
pub(crate) unsafe fn visit_payload_8(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type27::visit(input, depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type5::visit((input).wrapping_add(8), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type144::visit((input).wrapping_add(24), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type23::visit((input).wrapping_add(40), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit((input).wrapping_add(72), depth.enter(1)?, encoder)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type111::visit(
            (input).wrapping_add(crate::extrinsic::call::width(80, 88)),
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
pub(crate) unsafe fn visit_payload_9(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type5::visit(input, depth.enter(1)?, encoder)?;
    }
    Ok(())
}
