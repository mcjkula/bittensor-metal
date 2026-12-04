//! The storage entry `System::ExecutionPhase`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::frame_system::phase::Phase;

/// Decodes all of the SCALE result of `System::ExecutionPhase`.
pub fn decode(input: &[u8]) -> Result<Phase, DecodeError> {
    fixed::complete(input, Phase::read)
}
/// The key of the storage entry `System::ExecutionPhase`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0xFF, 0x55, 0x3B, 0x5A, 0x98, 0x62, 0xA5, 0x16, 0x93, 0x9D, 0x82, 0xB3, 0xD3, 0xD8, 0x66, 0x1A,
];

/// Writes the storage key of `System::ExecutionPhase` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
