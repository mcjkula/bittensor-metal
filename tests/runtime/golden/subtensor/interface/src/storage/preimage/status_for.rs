//! The storage entry `Preimage::StatusFor`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_preimage::old_request_status::{self, OldRequestStatus};
use crate::registry::primitive_types::h256;

/// Decodes the complete SCALE result of `Preimage::StatusFor`.
pub fn decode(input: &[u8]) -> Result<OldRequestStatus, DecodeError> {
    fixed::complete(input, old_request_status::read)
}
/// The layout of the key of the storage entry `Preimage::StatusFor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `primitive_types::H256`.
    pub field_0: h256::H256,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorPreimageStatusForKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorPreimageStatusForKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 32;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    fn encode_parts_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.field_0.encode_into(rest)?;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 64;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4, 0x48, 0x25,
    0x55, 0xB1, 0xAE, 0x8E, 0xCE, 0xD5, 0x52, 0x2F, 0x3C, 0x40, 0x49, 0xBC, 0x84, 0xED, 0xA4, 0xA8,
];

/// Writes the storage key of `Preimage::StatusFor` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..32).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..64).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
