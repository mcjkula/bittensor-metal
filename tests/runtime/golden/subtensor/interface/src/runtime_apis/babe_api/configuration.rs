//! The runtime API method `BabeApi::configuration`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_babe::babe_configuration::BabeConfiguration;

/// Decodes the complete SCALE result of `BabeApi::configuration`.
pub fn decode(input: &[u8]) -> Result<BabeConfiguration<'_>, DecodeError> {
    fixed::complete(input, BabeConfiguration::read)
}
/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
