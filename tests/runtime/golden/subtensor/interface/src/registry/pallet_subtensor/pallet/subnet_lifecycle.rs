//! The type `SubtensorModule::SubnetState` stored value.

use crate::fixed::{self, DecodeError};

/// The stored value of `SubtensorModule::SubnetState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SubnetLifecycle {
    /// The upstream `Registered` variant.
    Registered = 0,
    /// The upstream `Started` variant.
    Started = 1,
    /// The upstream `PendingDissolution` variant.
    PendingDissolution = 2,
    /// The upstream `Dissolving` variant.
    Dissolving = 3,
}

const _: () = assert!(
    size_of::<SubnetLifecycle>() == 1 && align_of::<SubnetLifecycle>() == 1,
    "one SCALE tag byte"
);

impl SubnetLifecycle {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Registered,
            1 => Self::Started,
            2 => Self::PendingDissolution,
            3 => Self::Dissolving,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
