//! The runtime API method `BabeApi::generate_key_ownership_proof`.

use scale::output::EncodeError;

use crate::registry::sp_consensus_babe::app::public::Public;
use crate::registry::sp_consensus_slots::slot::Slot;
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The layout of the inputs of `BabeApi::generate_key_ownership_proof`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `slot`, of type `sp_consensus_slots::Slot`.
    pub slot: Slot,
    /// The field `authority_id`, of type `sp_consensus_babe::app::Public`.
    pub authority_id: Public,
}

const _: () = assert!(
    size_of::<Input>() == 40,
    "`BittensorMetalNodeSubtensorBabeApiGenerateKeyOwnershipProofInput` is 40 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorBabeApiGenerateKeyOwnershipProofInput` is aligned to 8"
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
        rest = self.slot.encode_into(rest)?;
        rest = self.authority_id.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the complete result of `BabeApi::generate_key_ownership_proof`.
pub fn decode(encoded: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    output::decode_optional_bytes(encoded)
}
