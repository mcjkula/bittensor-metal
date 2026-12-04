//! The storage entry `SubtensorModule::TaoInRefundDeploymentBlock`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::TaoInRefundDeploymentBlock`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xDC, 0x42, 0x5F, 0xA1, 0x2C, 0x08, 0x16, 0xE6, 0x36, 0xAF, 0x7A, 0x23, 0xEC, 0x31, 0xD9, 0x77,
];

/// Writes the storage key of `SubtensorModule::TaoInRefundDeploymentBlock` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TaoInRefundDeploymentBlock`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
