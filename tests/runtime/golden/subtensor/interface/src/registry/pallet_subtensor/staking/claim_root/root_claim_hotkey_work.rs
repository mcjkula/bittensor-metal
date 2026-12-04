//! The type `pallet_subtensor::staking::claim_root::RootClaimHotkeyWork`.

use crate::fixed::{self, DecodeError};

/// Decodes the SCALE option at the start of the input.
pub(crate) fn read_optional(
    input: &[u8],
) -> Result<(Option<RootClaimHotkeyWork>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((None, rest)),
        1 => {
            let (value, rest) = RootClaimHotkeyWork::decode(rest)?;
            Ok((Some(value), rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

/// The layout of `pallet_subtensor::staking::claim_root::RootClaimHotkeyWork`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RootClaimHotkeyWork {
    /// The field `rows`, of type `u32`.
    pub rows: u32,
    /// The field `queued`, of type `u32`.
    pub queued: u32,
    /// The field `new_rows`, of type `u32`.
    pub new_rows: u32,
}

const _: () = assert!(
    size_of::<RootClaimHotkeyWork>() == 12,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingClaimRootRootClaimHotkeyWork` is 12 bytes"
);
const _: () = assert!(
    align_of::<RootClaimHotkeyWork>() == 4,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingClaimRootRootClaimHotkeyWork` is aligned to 4"
);

impl RootClaimHotkeyWork {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 12;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (rows, rest) = fixed::scalar::<u32>(rest)?;
        let (queued, rest) = fixed::scalar::<u32>(rest)?;
        let (new_rows, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { rows, queued, new_rows }, rest))
    }
}
