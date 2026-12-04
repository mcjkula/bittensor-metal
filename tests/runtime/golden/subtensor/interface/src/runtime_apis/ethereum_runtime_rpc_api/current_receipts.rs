//! The runtime API method `EthereumRuntimeRPCApi::current_receipts`.

use crate::fixed::{self, DecodeError};
use crate::registry::variants::ethereum_runtime_rpc_api_current_receipts::{self, OptionKind};

/// Decodes the complete SCALE result of `EthereumRuntimeRPCApi::current_receipts`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, ethereum_runtime_rpc_api_current_receipts::read)
}
/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
