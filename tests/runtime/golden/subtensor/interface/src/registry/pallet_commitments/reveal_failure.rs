//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RevealFailure {
    /// The upstream `SignatureDeserialize` variant.
    SignatureDeserialize = 0,
    /// The upstream `CiphertextDeserialize` variant.
    CiphertextDeserialize = 1,
    /// The upstream `Decrypt` variant.
    Decrypt = 2,
    /// The upstream `EmptyPlaintext` variant.
    EmptyPlaintext = 3,
    /// The upstream `PulseExpired` variant.
    PulseExpired = 4,
    /// The upstream `RoundMismatch` variant.
    RoundMismatch = 5,
}

const _: () = assert!(
    size_of::<RevealFailure>() == 1 && align_of::<RevealFailure>() == 1,
    "one SCALE tag byte"
);

impl RevealFailure {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::SignatureDeserialize,
            1 => Self::CiphertextDeserialize,
            2 => Self::Decrypt,
            3 => Self::EmptyPlaintext,
            4 => Self::PulseExpired,
            5 => Self::RoundMismatch,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
