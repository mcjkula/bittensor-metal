//! The call `Balances::force_adjust_total_issuance`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_balances::adjustment_direction::AdjustmentDirection;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Balances` in the runtime.
pub const PALLET_INDEX: u8 = 5;

/// The index of the call `Balances::force_adjust_total_issuance` in its pallet.
pub const CALL_INDEX: u8 = 9;

/// The input of the arguments of the call `Balances::force_adjust_total_issuance`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `direction`, of type `pallet_balances::types::AdjustmentDirection`.
    pub direction: AdjustmentDirection,
    /// The field `delta`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    pub delta: TaoBalance,
}

impl Encode for Arguments {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.direction.encoded_len(lent)?)?;
        size = input::add(size, input::compact_len(u128::from(self.delta.value)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.direction.write(rest)?;
        rest = input::write_compact(u128::from(self.delta.value), rest)?;
        Ok(rest)
    }
}
