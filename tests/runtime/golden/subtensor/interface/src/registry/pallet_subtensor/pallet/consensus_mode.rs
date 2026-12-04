//! The type `System.Events`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ConsensusMode {
    /// The upstream `Current` variant.
    Current = 0,
    /// The upstream `Previous` variant.
    Previous = 1,
    /// The upstream `Auto` variant.
    Auto = 2,
}

const _: () = assert!(
    size_of::<ConsensusMode>() == 1 && align_of::<ConsensusMode>() == 1,
    "one SCALE tag byte"
);

impl ConsensusMode {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Current,
            1 => Self::Previous,
            2 => Self::Auto,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
impl Encode for ConsensusMode {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Current => input::write_bytes(&[0], output),
            Self::Previous => input::write_bytes(&[1], output),
            Self::Auto => input::write_bytes(&[2], output),
        }
    }
}
