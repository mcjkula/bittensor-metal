//! The type `TransactionPayment::StorageVersion` stored value.

use crate::fixed::{self, DecodeError};

/// The stored value of `TransactionPayment::StorageVersion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Releases {
    /// The upstream `V1Ancient` variant.
    V1Ancient = 0,
    /// The upstream `V2` variant.
    V2 = 1,
}

const _: () =
    assert!(size_of::<Releases>() == 1 && align_of::<Releases>() == 1, "one SCALE tag byte");

impl Releases {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::V1Ancient,
            1 => Self::V2,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
