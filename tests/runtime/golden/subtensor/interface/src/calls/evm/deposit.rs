//! The call `EVM::deposit`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::primitive_types::h160;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `EVM` in the runtime.
pub const PALLET_INDEX: u8 = 22;

/// The index of the call `EVM::deposit` in its pallet.
pub const CALL_INDEX: u8 = 6;

/// The input of the arguments of the call `EVM::deposit`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `address`, of type `primitive_types::H160`.
    pub address: h160::H160,
    /// The field `value`, of type `Option`.
    pub value: Option<TaoBalance>,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, h160::H160::ENCODED_BYTES)?;
        match self.value {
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
        rest = self.address.encode_into(rest).map_err(input::short)?;
        match self.value {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        Ok(rest)
    }
}
