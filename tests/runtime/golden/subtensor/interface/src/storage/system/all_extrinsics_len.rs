//! The storage entry `System::AllExtrinsicsLen`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `System::AllExtrinsicsLen`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0xA8, 0x6D, 0xA5, 0xA9, 0x32, 0x68, 0x4F, 0x19, 0x95, 0x39, 0x83, 0x6F, 0xCB, 0x8C, 0x88, 0x6F,
];

/// Writes the storage key of `System::AllExtrinsicsLen` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `System::AllExtrinsicsLen`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
