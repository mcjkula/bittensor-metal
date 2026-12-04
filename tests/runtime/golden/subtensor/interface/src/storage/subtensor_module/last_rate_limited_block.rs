//! The storage entry `SubtensorModule::LastRateLimitedBlock`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_subtensor::rate_limit_key::RateLimitKey;

/// The input of the key of the storage entry `SubtensorModule::LastRateLimitedBlock`.
#[derive(Debug, Clone, Copy)]
pub struct Key {
    /// The field `field_0`, of type `pallet_subtensor::RateLimitKey`.
    pub field_0: RateLimitKey,
}

impl Encode for Key {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 32;
        size = input::add(size, self.field_0.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(
            &[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7E, 0x1A, 0xCD, 0xAA, 0x20, 0x02, 0xF0, 0x50, 0x58, 0x24, 0xE2, 0x5A,
                0x59, 0x0C, 0x1B, 0x71,
            ],
            output,
        )?;
        rest = self.field_0.write(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SubtensorModule::LastRateLimitedBlock`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
