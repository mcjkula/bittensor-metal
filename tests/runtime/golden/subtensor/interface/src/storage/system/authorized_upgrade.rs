//! The storage entry `System::AuthorizedUpgrade`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::frame_system::code_upgrade_authorization::CodeUpgradeAuthorization;

/// The key of the storage entry `System::AuthorizedUpgrade`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0x2F, 0xA9, 0xF1, 0xBF, 0x25, 0x56, 0x78, 0x08, 0x77, 0x1B, 0xFF, 0x09, 0x1D, 0xC8, 0x9E, 0xCD,
];

/// Writes the storage key of `System::AuthorizedUpgrade` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `System::AuthorizedUpgrade`.
pub fn decode(input: &[u8]) -> Result<CodeUpgradeAuthorization, DecodeError> {
    fixed::complete(input, CodeUpgradeAuthorization::decode)
}
