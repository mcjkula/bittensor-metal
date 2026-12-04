//! The type `MevShield` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `MevShield` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `BadEncKeyLen` variant.
    InvalidEncKeyLen = 0,
    /// The upstream `Unreachable` variant.
    Unreachable = 1,
    /// The upstream `TooManyPendingExtrinsics` variant.
    TooManyPendingExtrinsics = 2,
    /// The upstream `WeightExceedsAbsoluteMax` variant.
    WeightExceedsAbsoluteMax = 3,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::InvalidEncKeyLen,
            1 => Self::Unreachable,
            2 => Self::TooManyPendingExtrinsics,
            3 => Self::WeightExceedsAbsoluteMax,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
