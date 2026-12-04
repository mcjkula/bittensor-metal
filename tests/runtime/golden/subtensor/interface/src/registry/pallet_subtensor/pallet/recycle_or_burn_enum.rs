//! The type `SubtensorModule::RecycleOrBurn` stored value.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The stored value of `SubtensorModule::RecycleOrBurn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RecycleOrBurnEnum {
    /// The upstream `Burn` variant.
    Burn = 0,
    /// The upstream `Recycle` variant.
    Recycle = 1,
}

const _: () = assert!(
    size_of::<RecycleOrBurnEnum>() == 1 && align_of::<RecycleOrBurnEnum>() == 1,
    "one SCALE tag byte"
);

impl RecycleOrBurnEnum {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Burn,
            1 => Self::Recycle,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
impl Encode for RecycleOrBurnEnum {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Burn => input::write_bytes(&[0], output),
            Self::Recycle => input::write_bytes(&[1], output),
        }
    }
}
