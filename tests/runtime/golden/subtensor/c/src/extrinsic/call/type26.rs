//! Checked traversal of
//! `BittensorMetalNodeSubtensorPalletDrandTypesBeaconConfigurationPayload`.

use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// Visits the active fields of `BittensorMetalNodeSubtensorPalletDrandTypesBeaconConfigurationPayload`.
///
/// # Safety
///
/// The caller initializes the active fields of `BittensorMetalNodeSubtensorPalletDrandTypesBeaconConfigurationPayload` and lends all referenced objects.
pub(crate) unsafe fn visit(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>(input)?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type80::visit(
            (input).wrapping_add(crate::extrinsic::call::width(4, 8)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type78::visit(
            (input).wrapping_add(crate::extrinsic::call::width(52, 96)),
            depth.enter(1)?,
            encoder,
        )?;
    }
    Ok(())
}
