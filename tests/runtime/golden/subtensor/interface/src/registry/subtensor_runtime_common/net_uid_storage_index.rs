//! The type `subtensor_runtime_common::NetUidStorageIndex`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// The layout of `subtensor_runtime_common::NetUidStorageIndex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct NetUidStorageIndex {
    /// The field `value`, of type `u16`.
    pub value: u16,
}

const _: () = assert!(
    size_of::<NetUidStorageIndex>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorRuntimeCommonNetUidStorageIndex` is 2 bytes"
);
const _: () = assert!(
    align_of::<NetUidStorageIndex>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorRuntimeCommonNetUidStorageIndex` is aligned to 2"
);

impl NetUidStorageIndex {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 2;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u16>(rest)?;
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
