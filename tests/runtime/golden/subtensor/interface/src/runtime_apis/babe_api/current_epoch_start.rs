//! The runtime API method `BabeApi::current_epoch_start`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_slots::slot::Slot;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `BabeApi::current_epoch_start`.
pub fn decode(input: &[u8]) -> Result<Slot, DecodeError> {
    fixed::complete(input, Slot::decode)
}
