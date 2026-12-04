//! The storage entry `Balances::Reserves`.

use metadata::decode::pallet::StorageHasher;
use metadata::registry::TypeId;
use metadata::storage;
use scale::output::EncodeError;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The layout of the key of the storage entry `Balances::Reserves`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () =
    assert!(size_of::<Key>() == 32, "`BittensorMetalNodeSubtensorBalancesReservesKey` is 32 bytes");
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorBalancesReservesKey` is aligned to 1"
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

/// Decodes the complete result of `Balances::Reserves`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(448), None)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 80;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1, 0x5C, 0x2F,
    0x60, 0xC9, 0xAB, 0x73, 0x84, 0xF3, 0x6F, 0x3D, 0xE7, 0x9A, 0x68, 0x5F, 0xA2, 0x2B, 0x44, 0x91,
];

/// Writes the storage key of `Balances::Reserves` and returns its length.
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
