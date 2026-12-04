//! The storage entry `Grandpa::SetIdSession`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// The layout of the key of the storage entry `Grandpa::SetIdSession`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `u64`.
    pub field_0: u64,
}

const _: () = assert!(
    size_of::<Key>() == 8,
    "`BittensorMetalNodeSubtensorGrandpaSetIdSessionKey` is 8 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 8,
    "`BittensorMetalNodeSubtensorGrandpaSetIdSessionKey` is aligned to 8"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 8;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    fn encode_parts_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (field_0_wire, after_field_0) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_0_wire = self.field_0.to_wire();
        rest = after_field_0;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 48;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78, 0xDC,
    0xD4, 0x7C, 0xB8, 0xF5, 0x32, 0x8A, 0xF7, 0x43, 0xDD, 0xFB, 0x36, 0x1E, 0x71, 0x80, 0xE7, 0xFC,
];

/// Writes the storage key of `Grandpa::SetIdSession` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..8).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(32..48).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Grandpa::SetIdSession`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
