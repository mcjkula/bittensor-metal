//! The runtime API method `BabeApi::current_epoch`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_babe::epoch::Epoch;

/// Decodes the complete SCALE result of `BabeApi::current_epoch`.
pub fn decode(input: &[u8]) -> Result<Epoch<'_>, DecodeError> {
    fixed::complete(input, Epoch::read)
}
/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
