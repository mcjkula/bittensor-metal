//! The call `Contracts::upload_code`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_contracts::wasm::determinism::Determinism;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Contracts` in the runtime.
pub const PALLET_INDEX: u8 = 29;

/// The index of the call `Contracts::upload_code` in its pallet.
pub const CALL_INDEX: u8 = 3;

/// The input of the arguments of the call `Contracts::upload_code`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `code`, of type `Vec<u8>`.
    pub code: &'input [u8],
    /// The field `storage_deposit_limit`, of type `Option`.
    pub storage_deposit_limit: Option<TaoBalance>,
    /// The field `determinism`, of type `pallet_contracts::wasm::Determinism`.
    pub determinism: Determinism,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.code.len(), 1)?)?;
        match self.storage_deposit_limit {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, input::compact_len(u128::from(value0.value)))?;
            }
        }
        size = input::add(size, self.determinism.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.code.len(), rest)?;
        rest = input::write_bytes(self.code, rest)?;
        match self.storage_deposit_limit {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_compact(u128::from(value0.value), rest)?;
            }
        }
        rest = self.determinism.write(rest)?;
        Ok(rest)
    }
}
