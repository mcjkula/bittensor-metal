//! The type `substrate_fixed::FixedU128`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The layout of `substrate_fixed::FixedU128`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct FixedU128 {
    /// The field `bits`, of type `u128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<FixedU128>() == 16,
    "`BittensorMetalNodeSubtensorSubstrateFixedFixedU128` is 16 bytes"
);
const _: () = assert!(
    align_of::<FixedU128>() == 1,
    "`BittensorMetalNodeSubtensorSubstrateFixedFixedU128` is aligned to 1"
);

impl FixedU128 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `bits`.
    pub const BITS_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (bits, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        Ok((Self { bits }, rest))
    }
    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (bits_wire, after_bits) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *bits_wire = self.bits;
        rest = after_bits;
        Ok(rest)
    }
}
