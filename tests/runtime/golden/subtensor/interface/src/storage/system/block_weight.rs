//! The storage entry `System::BlockWeight`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::results::system_block_weight::SystemBlockWeight;

/// Decodes the complete SCALE value of `System::BlockWeight`.
pub fn decode(input: &[u8]) -> Result<SystemBlockWeight, DecodeError> {
    fixed::complete(input, |rest| {
        let (normal, rest) = Weight::read(rest)?;
        let (operational, rest) = Weight::read(rest)?;
        let (mandatory, rest) = Weight::read(rest)?;
        Ok((SystemBlockWeight { normal, operational, mandatory }, rest))
    })
}
/// The key of the storage entry `System::BlockWeight`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0x34, 0xAB, 0xF5, 0xCB, 0x34, 0xD6, 0x24, 0x43, 0x78, 0xCD, 0xDB, 0xF1, 0x8E, 0x84, 0x9D, 0x96,
];

/// Writes the storage key of `System::BlockWeight` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
