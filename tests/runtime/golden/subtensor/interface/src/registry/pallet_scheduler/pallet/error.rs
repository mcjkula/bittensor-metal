//! The type `Scheduler` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Scheduler` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `FailedToSchedule` variant.
    FailedToSchedule = 0,
    /// The upstream `NotFound` variant.
    NotFound = 1,
    /// The upstream `TargetBlockNumberInPast` variant.
    TargetBlockNumberInPast = 2,
    /// The upstream `RescheduleNoChange` variant.
    RescheduleNoChange = 3,
    /// The upstream `Named` variant.
    Named = 4,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::FailedToSchedule,
            1 => Self::NotFound,
            2 => Self::TargetBlockNumberInPast,
            3 => Self::RescheduleNoChange,
            4 => Self::Named,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
