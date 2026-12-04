//! The type `sp_consensus_babe.BabeConfiguration`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `sp_consensus_babe.BabeConfiguration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AllowedSlots {
    /// The upstream `PrimarySlots` variant.
    Primary = 0,
    /// The upstream `PrimaryAndSecondaryPlainSlots` variant.
    WithSecondaryPlain = 1,
    /// The upstream `PrimaryAndSecondaryVRFSlots` variant.
    WithSecondaryVrf = 2,
}

const _: () = assert!(
    size_of::<AllowedSlots>() == 1 && align_of::<AllowedSlots>() == 1,
    "one SCALE tag byte"
);

impl AllowedSlots {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Primary,
            1 => Self::WithSecondaryPlain,
            2 => Self::WithSecondaryVrf,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
