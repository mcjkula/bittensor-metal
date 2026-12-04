//! The runtime API method `EthereumRuntimeRPCApi::elasticity`.

use crate::fixed::DecodeError;
use crate::registry::sp_arithmetic::per_things::permill::{self, Permill};

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::elasticity`.
pub fn decode(input: &[u8]) -> Result<Option<Permill>, DecodeError> {
    permill::decode_optional(input)
}
