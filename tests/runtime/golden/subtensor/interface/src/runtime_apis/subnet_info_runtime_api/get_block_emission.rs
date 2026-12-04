//! The runtime API method `SubnetInfoRuntimeApi::get_block_emission`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `SubnetInfoRuntimeApi::get_block_emission`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
