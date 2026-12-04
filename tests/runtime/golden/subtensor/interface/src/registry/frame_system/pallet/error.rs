//! The type `System` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `System` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `InvalidSpecName` variant.
    InvalidSpecName = 0,
    /// The upstream `SpecVersionNeedsToIncrease` variant.
    SpecVersionNeedsToIncrease = 1,
    /// The upstream `FailedToExtractRuntimeVersion` variant.
    FailedToExtractRuntimeVersion = 2,
    /// The upstream `NonDefaultComposite` variant.
    NonDefaultComposite = 3,
    /// The upstream `NonZeroRefCount` variant.
    NonZeroRefCount = 4,
    /// The upstream `CallFiltered` variant.
    CallFiltered = 5,
    /// The upstream `MultiBlockMigrationsOngoing` variant.
    MultiBlockMigrationsOngoing = 6,
    /// The upstream `NothingAuthorized` variant.
    NothingAuthorized = 7,
    /// The upstream `Unauthorized` variant.
    Unauthorized = 8,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::InvalidSpecName,
            1 => Self::SpecVersionNeedsToIncrease,
            2 => Self::FailedToExtractRuntimeVersion,
            3 => Self::NonDefaultComposite,
            4 => Self::NonZeroRefCount,
            5 => Self::CallFiltered,
            6 => Self::MultiBlockMigrationsOngoing,
            7 => Self::NothingAuthorized,
            8 => Self::Unauthorized,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
