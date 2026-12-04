//! The type `sp_consensus_aura::sr25519::app_sr25519::Public`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The layout of `sp_consensus_aura::sr25519::app_sr25519::Public`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Public {
    /// The field `value`, of type `[u8; 32]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<Public>() == 32,
    "`BittensorMetalNodeSubtensorSpConsensusAuraSr25519AppSr25519Public` is 32 bytes"
);
const _: () = assert!(
    align_of::<Public>() == 1,
    "`BittensorMetalNodeSubtensorSpConsensusAuraSr25519AppSr25519Public` is aligned to 1"
);

impl Public {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 32;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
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
        let (value_wire, after_value) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *value_wire = self.value;
        rest = after_value;
        Ok(rest)
    }
}
