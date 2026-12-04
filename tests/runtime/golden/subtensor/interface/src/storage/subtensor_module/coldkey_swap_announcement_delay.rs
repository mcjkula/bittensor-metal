//! The storage entry `SubtensorModule::ColdkeySwapAnnouncementDelay`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::ColdkeySwapAnnouncementDelay`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xA1, 0xE9, 0x4C, 0xF4, 0x9B, 0x8D, 0x02, 0xB2, 0xBB, 0x67, 0x4B, 0x40, 0x7E, 0x7A, 0x38, 0x32,
];

/// Writes the storage key of `SubtensorModule::ColdkeySwapAnnouncementDelay` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::ColdkeySwapAnnouncementDelay`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
