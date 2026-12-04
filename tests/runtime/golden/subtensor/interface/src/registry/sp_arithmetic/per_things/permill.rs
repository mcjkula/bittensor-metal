//! The type `sp_arithmetic::per_things::Permill`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// The layout of `sp_arithmetic::per_things::Permill`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Permill {
    /// The field `value`, of type `u32`.
    pub value: u32,
}

const _: () = assert!(
    size_of::<Permill>() == 4,
    "`BittensorMetalNodeSubtensorSpArithmeticPerThingsPermill` is 4 bytes"
);
const _: () = assert!(
    align_of::<Permill>() == 4,
    "`BittensorMetalNodeSubtensorSpArithmeticPerThingsPermill` is aligned to 4"
);

impl Permill {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { value }, rest))
    }
    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (value_wire, after_value) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *value_wire = self.value.to_wire();
        rest = after_value;
        Ok(rest)
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<Permill>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = Permill::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}
