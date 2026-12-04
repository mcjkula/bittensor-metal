//! The storage entry `SubtensorModule::MechWeightDelegateMoveQueue`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::pending_mech_weight_delegate_move::PendingMechWeightDelegateMove;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the key of the storage entry `SubtensorModule::MechWeightDelegateMoveQueue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    pub field_1: AccountId32,
    /// The field `field_2`, of type `subtensor_runtime_common::MechId`.
    pub field_2: MechId,
}

const _: () = assert!(
    size_of::<Key>() == 36,
    "`BittensorMetalNodeSubtensorSubtensorModuleMechWeightDelegateMoveQueueKey` is 36 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleMechWeightDelegateMoveQueueKey` is aligned to 2"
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
        rest = self.field_2.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes all of the SCALE result of `SubtensorModule::MechWeightDelegateMoveQueue`.
pub fn decode(input: &[u8]) -> Result<PendingMechWeightDelegateMove, DecodeError> {
    fixed::complete(input, PendingMechWeightDelegateMove::read)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 83;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x8B, 0x3B, 0x02, 0x9F, 0xA4, 0xB1, 0xEE, 0xC9, 0xD3, 0x58, 0xC5, 0xBD, 0x5F, 0x38, 0x35, 0x22,
];

/// Writes the storage key of `SubtensorModule::MechWeightDelegateMoveQueue` and returns its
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
    let _: usize = storage::write_hashed_key(
        encoded.get(34..35).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(82..83).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
