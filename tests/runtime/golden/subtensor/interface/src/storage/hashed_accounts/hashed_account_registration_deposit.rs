//! The storage entry `HashedAccounts::HashedAccountRegistrationDeposit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The key of the storage entry `HashedAccounts::HashedAccountRegistrationDeposit`.
pub const KEY: [u8; 32] = [
    0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91, 0x70,
    0xBF, 0xB0, 0x25, 0x13, 0xEB, 0x8E, 0x89, 0xAF, 0xFC, 0xE2, 0x41, 0xE5, 0x33, 0x87, 0xC8, 0x2E,
];

/// Writes the storage key of `HashedAccounts::HashedAccountRegistrationDeposit` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `HashedAccounts::HashedAccountRegistrationDeposit`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
