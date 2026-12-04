//! The runtime API method `EthereumRuntimeRPCApi::author`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h160;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::author`.
pub fn decode(input: &[u8]) -> Result<h160::H160, DecodeError> {
    fixed::complete(input, h160::H160::decode)
}
