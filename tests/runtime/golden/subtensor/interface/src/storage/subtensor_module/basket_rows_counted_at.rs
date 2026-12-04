//! The storage entry `SubtensorModule::BasketRowsCountedAt`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::staking::claim_root::root_claim_hotkey_work::{
    self, RootClaimHotkeyWork,
};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The decoded fields of `SubtensorModule.BasketRowsCountedAt`.
#[derive(Debug, Clone, Copy)]
pub struct BasketRowsCountedAt {
    /// The `field_0` field of this event.
    pub field_0: u64,
    /// The `field_1` field of this event.
    pub field_1: u32,
    /// The `field_2` field of this event.
    pub field_2: Option<RootClaimHotkeyWork>,
}

impl BasketRowsCountedAt {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (field_0, rest) = fixed::scalar::<u64>(rest)?;
        let (field_1, rest) = fixed::scalar::<u32>(rest)?;
        let (field_2, rest) = root_claim_hotkey_work::read_optional(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}
/// Decodes the complete SCALE result of `SubtensorModule::BasketRowsCountedAt`.
pub fn decode(input: &[u8]) -> Result<BasketRowsCountedAt, DecodeError> {
    fixed::complete(input, BasketRowsCountedAt::read)
}
/// The layout of the key of the storage entry `SubtensorModule::BasketRowsCountedAt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorSubtensorModuleBasketRowsCountedAtKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleBasketRowsCountedAtKey` is aligned to 1"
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
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x13, 0xBE, 0x7E, 0xB0, 0x97, 0x36, 0xDD, 0xF7, 0x86, 0x6D, 0x4A, 0xF5, 0x1B, 0x2E, 0x89, 0xFA,
];

/// Writes the storage key of `SubtensorModule::BasketRowsCountedAt` and returns its length.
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
