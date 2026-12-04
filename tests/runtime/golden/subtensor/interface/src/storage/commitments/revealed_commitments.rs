//! The storage entry `Commitments::RevealedCommitments`.

use metadata::decode::pallet::StorageHasher;
use metadata::registry::TypeId;
use metadata::storage;
use scale::output::EncodeError;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The layout of the key of the storage entry `Commitments::RevealedCommitments`.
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
    "`BittensorMetalNodeSubtensorCommitmentsRevealedCommitmentsKey` is 34 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorCommitmentsRevealedCommitmentsKey` is aligned to 2"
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

/// Decodes the complete result of `Commitments::RevealedCommitments`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(595), None)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 74;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0x90, 0x55, 0xA2, 0xCF, 0xFD, 0x4B, 0x29, 0x6F, 0x38, 0xF2, 0xDE, 0x8D, 0x9B, 0x33, 0x3C, 0xAB,
];

/// Writes the storage key of `Commitments::RevealedCommitments` and returns its length.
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
    Ok(KEY_BYTES)
}
