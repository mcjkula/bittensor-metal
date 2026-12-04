//! The storage entry `HashedAccounts::EvmAliases`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of the key of the storage entry `HashedAccounts::EvmAliases`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `[u8; 20]`.
    pub field_0: [u8; Self::FIELD_0_BYTES],
}

const _: () = assert!(
    size_of::<Key>() == 20,
    "`BittensorMetalNodeSubtensorHashedAccountsEvmAliasesKey` is 20 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorHashedAccountsEvmAliasesKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 20;

    /// The elements of the field `field_0`.
    pub const FIELD_0_BYTES: usize = 20;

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
        let (field_0_wire, after_field_0) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_0_wire = self.field_0;
        rest = after_field_0;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 68;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91, 0x70,
    0x7F, 0x2C, 0x3D, 0x88, 0x44, 0xCF, 0x5F, 0x80, 0x61, 0xDA, 0xBE, 0x50, 0x00, 0x0F, 0x60, 0xE2,
];

/// Writes the storage key of `HashedAccounts::EvmAliases` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..20).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(32..68).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `HashedAccounts::EvmAliases`.
pub fn decode(input: &[u8]) -> Result<AccountId32, DecodeError> {
    fixed::complete(input, AccountId32::decode)
}
