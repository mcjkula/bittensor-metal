//! The runtime API method `EthereumRuntimeRPCApi::chain_id`.

use crate::fixed::{self, DecodeError};

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::chain_id`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
