//! The type `primitive_types::U256`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// The layout of `primitive_types::U256`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct U256 {
    /// The field `value`, of type `[u64; 4]`.
    pub value: [u64; Self::VALUE_LEN],
}

const _: () =
    assert!(size_of::<U256>() == 32, "`BittensorMetalNodeSubtensorPrimitiveTypesU256` is 32 bytes");
const _: () = assert!(
    align_of::<U256>() == 8,
    "`BittensorMetalNodeSubtensorPrimitiveTypesU256` is aligned to 8"
);

impl U256 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

    /// The elements of the field `value`.
    pub const VALUE_LEN: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u64>, [0; 4])?;
        Ok((Self { value }, rest))
    }
    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        for element in self.value {
            let (element_wire, after_element) =
                rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
            *element_wire = element.to_wire();
            rest = after_element;
        }
        Ok(rest)
    }
}
