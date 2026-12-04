//! The call `Crowdloan::update_cap`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Crowdloan` in the runtime.
pub const PALLET_INDEX: u8 = 27;

/// The index of the call `Crowdloan::update_cap` in its pallet.
pub const CALL_INDEX: u8 = 8;

/// The input of the arguments of the call `Crowdloan::update_cap`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `crowdloan_id`, of type `Compact<u32>`.
    pub crowdloan_id: u32,
    /// The field `new_cap`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    pub new_cap: TaoBalance,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::compact_len(u128::from(self.crowdloan_id)))?;
        size = input::add(size, input::compact_len(u128::from(self.new_cap.value)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_compact(u128::from(self.crowdloan_id), rest)?;
        rest = input::write_compact(u128::from(self.new_cap.value), rest)?;
        Ok(rest)
    }
}
