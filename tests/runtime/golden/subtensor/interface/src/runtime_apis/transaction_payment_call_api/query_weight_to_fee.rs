//! The runtime API method `TransactionPaymentCallApi::query_weight_to_fee`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The input of `TransactionPaymentCallApi::query_weight_to_fee`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `weight`, of type `sp_weights::weight_v2::Weight`.
    pub weight: Weight,
}

impl Encode for Input {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.weight.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.weight.write(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `TransactionPaymentCallApi::query_weight_to_fee`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
