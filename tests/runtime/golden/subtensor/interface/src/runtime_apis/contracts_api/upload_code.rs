//! The runtime API method `ContractsApi::upload_code`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_contracts::wasm::determinism::Determinism;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::variants::contracts_api_upload_code::{self, ResultKind};

/// Decodes the complete SCALE result of `ContractsApi::upload_code`.
pub fn decode(input: &[u8]) -> Result<ResultKind, DecodeError> {
    fixed::complete(input, contracts_api_upload_code::read)
}
/// The input of `ContractsApi::upload_code`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `origin`, of type `sp_core::crypto::AccountId32`.
    pub origin: AccountId32,
    /// The field `code`, of type `Vec<u8>`.
    pub code: &'input [u8],
    /// The field `storage_deposit_limit`, of type `Option`.
    pub storage_deposit_limit: Option<TaoBalance>,
    /// The field `determinism`, of type `pallet_contracts::wasm::Determinism`.
    pub determinism: Determinism,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, input::elements_len(self.code.len(), 1)?)?;
        match self.storage_deposit_limit {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, TaoBalance::ENCODED_BYTES)?;
            }
        }
        size = input::add(size, self.determinism.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.origin.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.code.len(), rest)?;
        rest = input::write_bytes(self.code, rest)?;
        match self.storage_deposit_limit {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = self.determinism.write(rest)?;
        Ok(rest)
    }
}
