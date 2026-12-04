//! The call `Contracts::call_old_weight`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Contracts` in the runtime.
pub const PALLET_INDEX: u8 = 29;

/// The index of the call `Contracts::call_old_weight` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The input of the arguments of the call `Contracts::call_old_weight`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `dest`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub destination: MultiAddress<'input>,
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    pub value: TaoBalance,
    /// The field `gas_limit`, of type `Compact<u64>`.
    pub gas_limit: u64,
    /// The field `storage_deposit_limit`, of type `Option`.
    pub storage_deposit_limit: Option<TaoBalance>,
    /// The field `data`, of type `Vec<u8>`.
    pub data: &'input [u8],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.destination.encoded_len(lent)?)?;
        size = input::add(size, input::compact_len(u128::from(self.value.value)))?;
        size = input::add(size, input::compact_len(u128::from(self.gas_limit)))?;
        match self.storage_deposit_limit {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, input::compact_len(u128::from(value0.value)))?;
            }
        }
        size = input::add(size, input::elements_len(self.data.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.destination.write(rest)?;
        rest = input::write_compact(u128::from(self.value.value), rest)?;
        rest = input::write_compact(u128::from(self.gas_limit), rest)?;
        match self.storage_deposit_limit {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_compact(u128::from(value0.value), rest)?;
            }
        }
        rest = input::write_prefix(self.data.len(), rest)?;
        rest = input::write_bytes(self.data, rest)?;
        Ok(rest)
    }
}
