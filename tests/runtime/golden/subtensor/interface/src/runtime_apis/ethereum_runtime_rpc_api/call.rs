//! The runtime API method `EthereumRuntimeRPCApi::call`.

use crate::fixed::{self, DecodeError};
use crate::registry::variants::ethereum_runtime_rpc_api_call::{self, ResultKind};

/// Decodes the complete SCALE result of `EthereumRuntimeRPCApi::call`.
pub fn decode(input: &[u8]) -> Result<ResultKind<'_>, DecodeError> {
    fixed::complete(input, ethereum_runtime_rpc_api_call::read)
}
