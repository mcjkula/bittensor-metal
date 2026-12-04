//! The storage entry `AdminUtils::HashedAccountsEnabled`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `AdminUtils::HashedAccountsEnabled`.
pub const KEY: [u8; 32] = [
    0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98, 0xAD,
    0x49, 0x13, 0x2E, 0x77, 0x8B, 0x2F, 0xAB, 0xEE, 0x5E, 0xBE, 0xD9, 0x46, 0x9A, 0x95, 0x61, 0xDA,
];

/// Writes the storage key of `AdminUtils::HashedAccountsEnabled` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `AdminUtils::HashedAccountsEnabled`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
