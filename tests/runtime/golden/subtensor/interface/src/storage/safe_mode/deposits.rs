//! The storage entry `SafeMode::Deposits`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of the key of the storage entry `SafeMode::Deposits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () =
    assert!(size_of::<Key>() == 36, "`BittensorMetalNodeSubtensorSafeModeDepositsKey` is 36 bytes");
const _: () = assert!(
    align_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorSafeModeDepositsKey` is aligned to 4"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 36;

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
        let (field_1_wire, after_field_1) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_1_wire = self.field_1.to_wire();
        rest = after_field_1;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 84;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xF3, 0x5B, 0x44, 0x95, 0x1B, 0x86, 0x06, 0x9D, 0x92, 0x73, 0xA9, 0x61, 0xF1, 0xE3, 0xFB, 0xEB,
    0x74, 0xA6, 0x14, 0xDB, 0x80, 0x21, 0xC6, 0xBD, 0x0A, 0x02, 0x8A, 0xAF, 0xDF, 0x29, 0xDD, 0x08,
];

/// Writes the storage key of `SafeMode::Deposits` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..32).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(32..72).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    let _: usize = storage::write_hashed_key(
        encoded.get(32..36).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(72..84).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `SafeMode::Deposits`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
