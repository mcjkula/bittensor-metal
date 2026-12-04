//! The runtime API method `SubnetInfoRuntimeApi::get_subnet_to_prune`.

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::net_uid::{self, NetUid};

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `SubnetInfoRuntimeApi::get_subnet_to_prune`.
pub fn decode(input: &[u8]) -> Result<Option<NetUid>, DecodeError> {
    net_uid::decode_optional(input)
}
