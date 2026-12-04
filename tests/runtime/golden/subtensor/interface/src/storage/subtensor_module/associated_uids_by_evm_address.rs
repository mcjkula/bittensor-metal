//! The storage entry `SubtensorModule::AssociatedUidsByEvmAddress`.

use metadata::decode::pallet::StorageHasher;
use metadata::registry::TypeId;
use metadata::storage;
use scale::output::EncodeError;

use crate::registry::primitive_types::h160;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The layout of the key of the storage entry `SubtensorModule::AssociatedUidsByEvmAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `primitive_types::H160`.
    pub field_1: h160::H160,
}

const _: () = assert!(
    size_of::<Key>() == 22,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedUidsByEvmAddressKey` is 22 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedUidsByEvmAddressKey` is aligned to 2"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 22;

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

/// Decodes the complete result of `SubtensorModule::AssociatedUidsByEvmAddress`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(533), None)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 70;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x91, 0x05, 0x73, 0x15, 0xD7, 0x99, 0xF5, 0x01, 0xBA, 0xB1, 0x8B, 0x11, 0xD6, 0xBB, 0x80, 0xDC,
];

/// Writes the storage key of `SubtensorModule::AssociatedUidsByEvmAddress` and returns its
/// length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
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
        encoded.get(2..22).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(42..70).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
