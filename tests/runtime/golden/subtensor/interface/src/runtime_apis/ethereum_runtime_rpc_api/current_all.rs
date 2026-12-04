//! The runtime API method `EthereumRuntimeRPCApi::current_all`.

use crate::fixed::{self, DecodeError};
use crate::registry::tuples::ethereum_runtime_rpc_api_current_all::EthereumRuntimeRpcApiCurrentAll;

/// Decodes the complete SCALE result of `EthereumRuntimeRPCApi::current_all`.
pub fn decode(input: &[u8]) -> Result<EthereumRuntimeRpcApiCurrentAll<'_>, DecodeError> {
    fixed::complete(input, EthereumRuntimeRpcApiCurrentAll::read)
}
/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
