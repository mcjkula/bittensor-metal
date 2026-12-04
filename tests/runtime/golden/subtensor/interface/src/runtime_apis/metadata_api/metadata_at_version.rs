//! The runtime API method `Metadata::metadata_at_version`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The layout of the inputs of `Metadata::metadata_at_version`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `version`, of type `u32`.
    pub version: u32,
}

const _: () = assert!(
    size_of::<Input>() == 4,
    "`BittensorMetalNodeSubtensorMetadataMetadataAtVersionInput` is 4 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 4,
    "`BittensorMetalNodeSubtensorMetadataMetadataAtVersionInput` is aligned to 4"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (version_wire, after_version) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *version_wire = self.version.to_wire();
        rest = after_version;
        Ok(rest)
    }
}

/// Decodes the complete result of `Metadata::metadata_at_version`.
pub fn decode(encoded: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    output::decode_optional_bytes(encoded)
}
