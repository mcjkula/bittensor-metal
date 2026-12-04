//! The storage entry `Proxy::AnnouncementValidFrom`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Proxy::AnnouncementValidFrom`.
pub const KEY: [u8; 32] = [
    0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3, 0x23,
    0x27, 0x89, 0xFA, 0x2D, 0x9E, 0xCE, 0x5B, 0x39, 0xD9, 0x0C, 0xAF, 0x60, 0xBF, 0x1E, 0x7E, 0x78,
];

/// Writes the storage key of `Proxy::AnnouncementValidFrom` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Proxy::AnnouncementValidFrom`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
