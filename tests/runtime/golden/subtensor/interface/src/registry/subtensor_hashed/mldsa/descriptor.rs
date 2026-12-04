//! The type `subtensor_hashed::mldsa::Descriptor`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// The layout of `subtensor_hashed::mldsa::Descriptor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Descriptor {
    /// The field `version`, of type `u8`.
    pub version: u8,
    /// The field `algorithm`, of type `u8`.
    pub algorithm: u8,
    /// The field `initial_commitment`, of type `[u8; 64]`.
    pub initial_commitment: [u8; Self::INITIAL_COMMITMENT_BYTES],
}

const _: () = assert!(
    size_of::<Descriptor>() == 66,
    "`BittensorMetalNodeSubtensorSubtensorHashedMldsaDescriptor` is 66 bytes"
);
const _: () = assert!(
    align_of::<Descriptor>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorHashedMldsaDescriptor` is aligned to 1"
);

impl Descriptor {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 66;

    /// The elements of the field `initial_commitment`.
    pub const INITIAL_COMMITMENT_BYTES: usize = 64;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (version, rest) = fixed::scalar::<u8>(rest)?;
        let (algorithm, rest) = fixed::scalar::<u8>(rest)?;
        let (initial_commitment, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 64])?;
        Ok((Self { version, algorithm, initial_commitment }, rest))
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
        let (version_wire, after_version) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *version_wire = self.version.to_wire();
        rest = after_version;
        let (algorithm_wire, after_algorithm) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *algorithm_wire = self.algorithm.to_wire();
        rest = after_algorithm;
        let (initial_commitment_wire, after_initial_commitment) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *initial_commitment_wire = self.initial_commitment;
        rest = after_initial_commitment;
        Ok(rest)
    }
}
