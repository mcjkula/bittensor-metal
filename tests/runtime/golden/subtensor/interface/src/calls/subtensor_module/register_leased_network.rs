//! The call `SubtensorModule::register_leased_network`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_arithmetic::per_things::percent::Percent;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::register_leased_network` in its pallet.
pub const CALL_INDEX: u8 = 110;

/// The input of the arguments of the call `SubtensorModule::register_leased_network`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `emissions_share`, of type `sp_arithmetic::per_things::Percent`.
    pub emissions_share: Percent,
    /// The field `end_block`, of type `Option`.
    pub end_block: Option<u32>,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, Percent::ENCODED_BYTES)?;
        match self.end_block {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, 4)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.emissions_share.encode_into(rest).map_err(input::short)?;
        match self.end_block {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_scalar(value0, rest)?;
            }
        }
        Ok(rest)
    }
}
