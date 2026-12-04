//! The runtime API method `ShieldApi::is_shielded_using_current_key`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The layout of the inputs of `ShieldApi::is_shielded_using_current_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `key_hash`, of type `[u8; 16]`.
    pub key_hash: [u8; Self::KEY_HASH_BYTES],
}

const _: () = assert!(
    size_of::<Input>() == 16,
    "`BittensorMetalNodeSubtensorShieldApiIsShieldedUsingCurrentKeyInput` is 16 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorShieldApiIsShieldedUsingCurrentKeyInput` is aligned to 1"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `key_hash`.
    pub const KEY_HASH_BYTES: usize = 16;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (key_hash_wire, after_key_hash) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *key_hash_wire = self.key_hash;
        rest = after_key_hash;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `ShieldApi::is_shielded_using_current_key`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
