//! The runtime API method `BetaBasketRuntimeApi::get_all_beta_pricing`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_subtensor::rpc_info::basket_info::beta_pricing_page::BetaPricingPage;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// Decodes the complete SCALE result of `BetaBasketRuntimeApi::get_all_beta_pricing`.
pub fn decode(input: &[u8]) -> Result<BetaPricingPage<'_>, DecodeError> {
    fixed::complete(input, BetaPricingPage::read)
}
/// The input of `BetaBasketRuntimeApi::get_all_beta_pricing`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `start_after`, of type `Option`.
    pub start_after: Option<AccountId32>,
    /// The field `limit`, of type `u32`.
    pub limit: u32,
}

impl Encode for Input {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        match self.start_after {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, AccountId32::ENCODED_BYTES)?;
            }
        }
        size = input::add(size, 4)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        match self.start_after {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = input::write_scalar(self.limit, rest)?;
        Ok(rest)
    }
}
