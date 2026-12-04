//! The view function `Proxy::is_superset`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;

/// The input of `Proxy::is_superset`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `to_check`, of type `subtensor_runtime_common::proxy::ProxyType`.
    pub to_check: ProxyType,
    /// The field `against`, of type `subtensor_runtime_common::proxy::ProxyType`.
    pub against: ProxyType,
}

impl Encode for Input {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 32;
        size = input::add(size, self.to_check.encoded_len(lent)?)?;
        size = input::add(size, self.against.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(
            &[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0x17, 0x14, 0xB0, 0x60, 0x7D, 0x62, 0xAF, 0x0A, 0x3B, 0x3B, 0x0A, 0xD2,
                0xC5, 0xD5, 0x5C, 0x58,
            ],
            output,
        )?;
        rest = self.to_check.write(rest)?;
        rest = self.against.write(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `Proxy::is_superset`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
