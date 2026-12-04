//! The runtime API method `GrandpaApi::grandpa_authorities`.

use metadata::registry::TypeId;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the complete result of `GrandpaApi::grandpa_authorities`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(34), None)
}
