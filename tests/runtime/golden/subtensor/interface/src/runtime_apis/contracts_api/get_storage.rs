//! The runtime API method `ContractsApi::get_storage`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::variants::contracts_api_get_storage::{self, ResultKind};

/// Decodes the complete SCALE result of `ContractsApi::get_storage`.
pub fn decode(input: &[u8]) -> Result<ResultKind<'_>, DecodeError> {
    fixed::complete(input, contracts_api_get_storage::read)
}
/// The input of `ContractsApi::get_storage`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `address`, of type `sp_core::crypto::AccountId32`.
    pub address: AccountId32,
    /// The field `key`, of type `Vec<u8>`.
    pub key: &'input [u8],
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, input::elements_len(self.key.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.address.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.key.len(), rest)?;
        rest = input::write_bytes(self.key, rest)?;
        Ok(rest)
    }
}
