//! The storage entry `HashedAccounts::DerivedAuthorities`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_hashed_accounts::mldsa::derived_authority_record::DerivedAuthorityRecord;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// Decodes the complete SCALE result of `HashedAccounts::DerivedAuthorities`.
pub fn decode(input: &[u8]) -> Result<DerivedAuthorityRecord<'_>, DecodeError> {
    fixed::complete(input, DerivedAuthorityRecord::read)
}
/// The layout of the key of the storage entry `HashedAccounts::DerivedAuthorities`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorHashedAccountsDerivedAuthoritiesKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorHashedAccountsDerivedAuthoritiesKey` is aligned to 1"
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
pub const KEY_BYTES: usize = 80;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91, 0x70,
    0xFD, 0xD4, 0xCC, 0x71, 0x8B, 0xD7, 0xC1, 0x57, 0x8E, 0x39, 0xA4, 0x14, 0x23, 0xC8, 0x20, 0x20,
];

/// Writes the storage key of `HashedAccounts::DerivedAuthorities` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..32).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(32..80).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
