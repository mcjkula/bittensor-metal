//! The type `pallet_multisig::Timepoint`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_multisig::Timepoint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Timepoint {
    /// The field `height`, of type `u32`.
    pub height: u32,
    /// The field `index`, of type `u32`.
    pub index: u32,
}

const _: () = assert!(
    size_of::<Timepoint>() == 8,
    "`BittensorMetalNodeSubtensorPalletMultisigTimepoint` is 8 bytes"
);
const _: () = assert!(
    align_of::<Timepoint>() == 4,
    "`BittensorMetalNodeSubtensorPalletMultisigTimepoint` is aligned to 4"
);

impl Timepoint {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (height, rest) = fixed::scalar::<u32>(rest)?;
        let (index, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { height, index }, rest))
    }
    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (height_wire, after_height) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *height_wire = self.height.to_wire();
        rest = after_height;
        let (index_wire, after_index) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *index_wire = self.index.to_wire();
        rest = after_index;
        Ok(rest)
    }
}
