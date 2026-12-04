//! The storage entry `Commitments::ChannelReservePayerOf`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

/// The layout of the key of the storage entry `Commitments::ChannelReservePayerOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUidStorageIndex`.
    pub field_0: NetUidStorageIndex,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    pub field_1: AccountId32,
    /// The field `field_2`, of type `u8`.
    pub field_2: u8,
}

const _: () = assert!(
    size_of::<Key>() == 36,
    "`BittensorMetalNodeSubtensorCommitmentsChannelReservePayerOfKey` is 36 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorCommitmentsChannelReservePayerOfKey` is aligned to 2"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 35;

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
        rest = self.field_1.encode_into(rest)?;
        let (field_2_wire, after_field_2) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_2_wire = self.field_2.to_wire();
        rest = after_field_2;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 75;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0x08, 0x46, 0x94, 0x4D, 0x47, 0xDB, 0xFE, 0xC6, 0x48, 0xE7, 0x63, 0xF7, 0x32, 0xEF, 0x69, 0x26,
];

/// Writes the storage key of `Commitments::ChannelReservePayerOf` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..2).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..34).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    let _: usize = storage::write_hashed_key(
        encoded.get(2..34).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(34..74).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    let _: usize = storage::write_hashed_key(
        encoded.get(34..35).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(74..75).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Commitments::ChannelReservePayerOf`.
pub fn decode(input: &[u8]) -> Result<AccountId32, DecodeError> {
    fixed::complete(input, AccountId32::decode)
}
