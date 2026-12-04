//! The runtime API method `EthereumRuntimeRPCApi::gas_limit_multiplier_support`.

use crate::fixed::{self, DecodeError, DecodedUnit};

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::gas_limit_multiplier_support`.
pub fn decode(input: &[u8]) -> Result<DecodedUnit, DecodeError> {
    fixed::unit(input)
}
