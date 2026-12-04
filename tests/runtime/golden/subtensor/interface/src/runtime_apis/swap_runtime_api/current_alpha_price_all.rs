//! The runtime API method `SwapRuntimeApi::current_alpha_price_all`.

use metadata::registry::TypeId;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the complete result of `SwapRuntimeApi::current_alpha_price_all`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(880), None)
}
