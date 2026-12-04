//! The type `sp_arithmetic::per_things::Percent`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// The layout of `sp_arithmetic::per_things::Percent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Percent {
    /// The field `value`, of type `u8`.
    pub value: u8,
}

const _: () = assert!(
    size_of::<Percent>() == 1,
    "`BittensorMetalNodeSubtensorSpArithmeticPerThingsPercent` is 1 bytes"
);
const _: () = assert!(
    align_of::<Percent>() == 1,
    "`BittensorMetalNodeSubtensorSpArithmeticPerThingsPercent` is aligned to 1"
);

impl Percent {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 1;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u8>(rest)?;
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
