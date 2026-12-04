//! The storage entry `EVM::DisableWhitelistCheck`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `EVM::DisableWhitelistCheck`.
pub const KEY: [u8; 32] = [
    0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5, 0xA1, 0x46,
    0xCA, 0xF9, 0x52, 0x74, 0xA6, 0x39, 0x09, 0x5F, 0xE6, 0x9F, 0xE6, 0xB5, 0xDF, 0x1F, 0x1B, 0x2E,
];

/// Writes the storage key of `EVM::DisableWhitelistCheck` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `EVM::DisableWhitelistCheck`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
