//! The storage entry `SubtensorModule::ColdkeyGammaHotkeys`.

use metadata::decode::pallet::StorageHasher;
use metadata::registry::TypeId;
use metadata::storage;
use scale::output::EncodeError;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The layout of the key of the storage entry `SubtensorModule::ColdkeyGammaHotkeys`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    pub field_1: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 34,
    "`BittensorMetalNodeSubtensorSubtensorModuleColdkeyGammaHotkeysKey` is 34 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleColdkeyGammaHotkeysKey` is aligned to 2"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 34;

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
        Ok(rest)
    }
}

/// Decodes the complete result of `SubtensorModule::ColdkeyGammaHotkeys`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(550), None)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 82;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xCB, 0xB3, 0x75, 0xAE, 0x0C, 0xA7, 0x8D, 0x39, 0x4C, 0x6D, 0x4E, 0x94, 0x92, 0x64, 0x1A, 0x88,
];

/// Writes the storage key of `SubtensorModule::ColdkeyGammaHotkeys` and returns its length.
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
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(34..82).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
