//! The runtime API method `EthereumRuntimeRPCApi::gas_price`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::u256;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::gas_price`.
pub fn decode(input: &[u8]) -> Result<u256::U256, DecodeError> {
    fixed::complete(input, u256::U256::decode)
}
