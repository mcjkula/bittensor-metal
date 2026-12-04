//! The storage entry `System::LastRuntimeUpgrade`.

use scale::output::EncodeError;

use crate::registry::frame_system::last_runtime_upgrade::LastRuntimeUpgrade;
use crate::results::DecodeError;

/// Decodes `System::LastRuntimeUpgrade`.
pub fn decode(encoded: &[u8]) -> Result<LastRuntimeUpgrade<'_>, DecodeError> {
    LastRuntimeUpgrade::read(encoded)
}
/// The key of the storage entry `System::LastRuntimeUpgrade`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0xF9, 0xCC, 0xE9, 0xC8, 0x88, 0x46, 0x9B, 0xB1, 0xA0, 0xDC, 0xEA, 0xA1, 0x29, 0x67, 0x2E, 0xF8,
];

/// Writes the storage key of `System::LastRuntimeUpgrade` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
