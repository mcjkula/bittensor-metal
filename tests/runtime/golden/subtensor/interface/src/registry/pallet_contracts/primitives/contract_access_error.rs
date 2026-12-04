//! The type `ContractsApi.get_storage`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `ContractsApi.get_storage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ContractAccessError {
    /// The upstream `DoesntExist` variant.
    DoesntExist = 0,
    /// The upstream `KeyDecodingFailed` variant.
    InvalidKeyDecoding = 1,
    /// The upstream `MigrationInProgress` variant.
    MigrationInProgress = 2,
}

const _: () = assert!(
    size_of::<ContractAccessError>() == 1 && align_of::<ContractAccessError>() == 1,
    "one SCALE tag byte"
);

impl ContractAccessError {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::DoesntExist,
            1 => Self::InvalidKeyDecoding,
            2 => Self::MigrationInProgress,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
