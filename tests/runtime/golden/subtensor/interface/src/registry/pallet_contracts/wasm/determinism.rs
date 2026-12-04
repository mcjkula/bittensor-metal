//! The type `pallet_contracts.wasm.Determinism`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `pallet_contracts.wasm.Determinism`.
#[derive(Debug, Clone, Copy)]
pub enum Determinism {
    /// The variant `Enforced`.
    Enforced,
    /// The variant `Relaxed`.
    Relaxed,
}

impl Encode for Determinism {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Enforced => input::write_bytes(&[0], output),
            Self::Relaxed => input::write_bytes(&[1], output),
        }
    }
}

impl Determinism {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Enforced,
            1 => Self::Relaxed,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
