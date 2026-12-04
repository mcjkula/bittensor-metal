//! The runtime API method `EthereumRuntimeRPCApi::current_block`.

use crate::fixed::{self, DecodeError};
use crate::registry::variants::ethereum_runtime_rpc_api_current_block::{self, OptionKind};

/// Decodes the complete SCALE result of `EthereumRuntimeRPCApi::current_block`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, ethereum_runtime_rpc_api_current_block::read)
}
/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
