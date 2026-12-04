//! The storage entry `SubtensorModule::TimelockedWeightCommits`.

use metadata::decode::pallet::StorageHasher;
use metadata::registry::TypeId;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The layout of the key of the storage entry `SubtensorModule::TimelockedWeightCommits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUidStorageIndex`.
    pub field_0: NetUidStorageIndex,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<Key>() == 16,
    "`BittensorMetalNodeSubtensorSubtensorModuleTimelockedWeightCommitsKey` is 16 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleTimelockedWeightCommitsKey` is aligned to 8"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 10;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    fn encode_parts_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.field_0.encode_into(rest)?;
        let (field_1_wire, after_field_1) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_1_wire = self.field_1.to_wire();
        rest = after_field_1;
        Ok(rest)
    }
}

/// Decodes the complete result of `SubtensorModule::TimelockedWeightCommits`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(515), None)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 58;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x11, 0x9E, 0x1C, 0x42, 0x8F, 0xF5, 0xC7, 0xC6, 0xDA, 0xC4, 0xC8, 0x88, 0xA1, 0x0D, 0x14, 0x43,
];

/// Writes the storage key of `SubtensorModule::TimelockedWeightCommits` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..2).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(32..42).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    let _: usize = storage::write_hashed_key(
        encoded.get(2..10).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(42..58).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
