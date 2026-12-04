//! The type `pallet_hashed_accounts.AccountRecord`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The SCALE variants of `pallet_hashed_accounts.AccountRecord`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Scheme {
    /// The upstream `Sr25519` variant.
    Sr25519 = 1,
    /// The upstream `Ed25519` variant.
    Ed25519 = 3,
}

const _: () = assert!(size_of::<Scheme>() == 1 && align_of::<Scheme>() == 1, "one SCALE tag byte");

impl Scheme {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            1 => Self::Sr25519,
            3 => Self::Ed25519,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
impl Encode for Scheme {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Sr25519 => input::write_bytes(&[1], output),
            Self::Ed25519 => input::write_bytes(&[3], output),
        }
    }
}
