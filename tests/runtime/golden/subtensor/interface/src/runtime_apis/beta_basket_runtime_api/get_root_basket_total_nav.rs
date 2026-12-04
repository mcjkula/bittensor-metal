//! The runtime API method `BetaBasketRuntimeApi::get_root_basket_total_nav`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `BetaBasketRuntimeApi::get_root_basket_total_nav`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
