//! The runtime API method `AuraApi::slot_duration`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_slots::slot_duration::SlotDuration;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the entire encoded value of `AuraApi::slot_duration`.
pub fn decode(input: &[u8]) -> Result<SlotDuration, DecodeError> {
    fixed::complete(input, SlotDuration::decode)
}
