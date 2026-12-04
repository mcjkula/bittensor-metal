//! The runtime API method `ContractsApi::instantiate`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_contracts::primitives::code::Code;
use crate::registry::records::contracts_api_instantiate::ContractResult;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// Decodes the complete SCALE result of `ContractsApi::instantiate`.
pub fn decode(input: &[u8]) -> Result<ContractResult<'_>, DecodeError> {
    fixed::complete(input, ContractResult::read)
}
/// The input of `ContractsApi::instantiate`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `origin`, of type `sp_core::crypto::AccountId32`.
    pub origin: AccountId32,
    /// The field `value`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub value: TaoBalance,
    /// The field `gas_limit`, of type `Option`.
    pub gas_limit: Option<Weight>,
    /// The field `storage_deposit_limit`, of type `Option`.
    pub storage_deposit_limit: Option<TaoBalance>,
    /// The field `code`, of type `pallet_contracts::primitives::Code`.
    pub code: Code<'input>,
    /// The field `data`, of type `Vec<u8>`.
    pub data: &'input [u8],
    /// The field `salt`, of type `Vec<u8>`.
    pub salt: &'input [u8],
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, TaoBalance::ENCODED_BYTES)?;
        match self.gas_limit {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, value0.encoded_len(lent)?)?;
            }
        }
        match self.storage_deposit_limit {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, TaoBalance::ENCODED_BYTES)?;
            }
        }
        size = input::add(size, self.code.encoded_len(lent)?)?;
        size = input::add(size, input::elements_len(self.data.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.salt.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.origin.encode_into(rest).map_err(input::short)?;
        rest = self.value.encode_into(rest).map_err(input::short)?;
        match self.gas_limit {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.write(rest)?;
            }
        }
        match self.storage_deposit_limit {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = self.code.write(rest)?;
        rest = input::write_prefix(self.data.len(), rest)?;
        rest = input::write_bytes(self.data, rest)?;
        rest = input::write_prefix(self.salt.len(), rest)?;
        rest = input::write_bytes(self.salt, rest)?;
        Ok(rest)
    }
}
