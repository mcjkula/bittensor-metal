//! The call `Crowdloan::set_max_contribution`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Crowdloan` in the runtime.
pub const PALLET_INDEX: u8 = 27;

/// The index of the call `Crowdloan::set_max_contribution` in its pallet.
pub const CALL_INDEX: u8 = 9;

/// The input of the arguments of the call `Crowdloan::set_max_contribution`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `crowdloan_id`, of type `Compact<u32>`.
    pub crowdloan_id: u32,
    /// The field `new_max_contribution`, of type `Option`.
    pub new_max_contribution: Option<TaoBalance>,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::compact_len(u128::from(self.crowdloan_id)))?;
        match self.new_max_contribution {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, TaoBalance::ENCODED_BYTES)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_compact(u128::from(self.crowdloan_id), rest)?;
        match self.new_max_contribution {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        Ok(rest)
    }
}
