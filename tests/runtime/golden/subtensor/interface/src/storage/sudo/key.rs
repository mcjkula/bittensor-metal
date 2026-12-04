//! The storage entry `Sudo::Key`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The key of the storage entry `Sudo::Key`.
pub const KEY: [u8; 32] = [
    0x5C, 0x0D, 0x11, 0x76, 0xA5, 0x68, 0xC1, 0xF9, 0x29, 0x44, 0x34, 0x0D, 0xBF, 0xED, 0x9E, 0x9C,
    0x53, 0x0E, 0xBC, 0xA7, 0x03, 0xC8, 0x59, 0x10, 0xE7, 0x16, 0x4C, 0xB7, 0xD1, 0xC9, 0xE4, 0x7B,
];

/// Writes the storage key of `Sudo::Key` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Sudo::Key`.
pub fn decode(input: &[u8]) -> Result<AccountId32, DecodeError> {
    fixed::complete(input, AccountId32::decode)
}
