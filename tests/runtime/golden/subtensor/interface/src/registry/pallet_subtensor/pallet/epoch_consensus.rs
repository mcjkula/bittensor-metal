//! The type `System.Events`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EpochConsensus {
    /// The upstream `Yuma` variant.
    Yuma = 0,
    /// The upstream `Null` variant.
    Null = 1,
}

const _: () = assert!(
    size_of::<EpochConsensus>() == 1 && align_of::<EpochConsensus>() == 1,
    "one SCALE tag byte"
);

impl EpochConsensus {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Yuma,
            1 => Self::Null,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
impl Encode for EpochConsensus {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Yuma => input::write_bytes(&[0], output),
            Self::Null => input::write_bytes(&[1], output),
        }
    }
}
