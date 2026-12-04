//! The storage entry `SubtensorModule::ColdkeySwapReannouncementDelay`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::ColdkeySwapReannouncementDelay`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x61, 0xB2, 0x9E, 0x17, 0xE0, 0xBC, 0xDE, 0xE3, 0x2F, 0xDA, 0x84, 0x45, 0x7C, 0xBB, 0x3F, 0xBF,
];

/// Writes the storage key of `SubtensorModule::ColdkeySwapReannouncementDelay` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::ColdkeySwapReannouncementDelay`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
