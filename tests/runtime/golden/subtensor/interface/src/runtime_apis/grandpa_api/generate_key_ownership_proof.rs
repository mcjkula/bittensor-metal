//! The runtime API method `GrandpaApi::generate_key_ownership_proof`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::sp_consensus_grandpa::app::public::Public;
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The layout of the inputs of `GrandpaApi::generate_key_ownership_proof`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `set_id`, of type `u64`.
    pub set_id: u64,
    /// The field `authority_id`, of type `sp_consensus_grandpa::app::Public`.
    pub authority_id: Public,
}

const _: () = assert!(
    size_of::<Input>() == 40,
    "`BittensorMetalNodeSubtensorGrandpaApiGenerateKeyOwnershipProofInput` is 40 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorGrandpaApiGenerateKeyOwnershipProofInput` is aligned to 8"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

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
        let (set_id_wire, after_set_id) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *set_id_wire = self.set_id.to_wire();
        rest = after_set_id;
        rest = self.authority_id.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the complete result of `GrandpaApi::generate_key_ownership_proof`.
pub fn decode(encoded: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    output::decode_optional_bytes(encoded)
}
