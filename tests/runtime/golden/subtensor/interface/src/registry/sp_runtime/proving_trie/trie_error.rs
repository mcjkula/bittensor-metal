//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TrieError {
    /// The upstream `DuplicateKey` variant.
    DuplicateKey = 5,
    /// The upstream `ExtraneousHashReference` variant.
    ExtraneousHashReference = 8,
    /// The upstream `ExtraneousNode` variant.
    ExtraneousNode = 6,
    /// The upstream `ExtraneousValue` variant.
    ExtraneousValue = 7,
    /// The upstream `IncompleteDatabase` variant.
    IncompleteDatabase = 1,
    /// The upstream `IncompleteProof` variant.
    IncompleteProof = 11,
    /// The upstream `InvalidChildReference` variant.
    InvalidChildReference = 9,
    /// The upstream `InvalidHash` variant.
    InvalidHash = 4,
    /// The upstream `InvalidStateRoot` variant.
    InvalidStateRoot = 0,
    /// The upstream `DecodeError` variant.
    MalformedProofNode = 13,
    /// The upstream `DecoderError` variant.
    MalformedTrieItem = 3,
    /// The upstream `RootMismatch` variant.
    RootMismatch = 12,
    /// The upstream `ValueAtIncompleteKey` variant.
    ValueAtIncompleteKey = 2,
    /// The upstream `ValueMismatch` variant.
    ValueMismatch = 10,
}

const _: () =
    assert!(size_of::<TrieError>() == 1 && align_of::<TrieError>() == 1, "one SCALE tag byte");

impl TrieError {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::InvalidStateRoot,
            1 => Self::IncompleteDatabase,
            2 => Self::ValueAtIncompleteKey,
            3 => Self::MalformedTrieItem,
            4 => Self::InvalidHash,
            5 => Self::DuplicateKey,
            6 => Self::ExtraneousNode,
            7 => Self::ExtraneousValue,
            8 => Self::ExtraneousHashReference,
            9 => Self::InvalidChildReference,
            10 => Self::ValueMismatch,
            11 => Self::IncompleteProof,
            12 => Self::RootMismatch,
            13 => Self::MalformedProofNode,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
