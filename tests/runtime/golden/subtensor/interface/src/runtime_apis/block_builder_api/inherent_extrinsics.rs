//! The operation `BlockBuilder::inherent_extrinsics`.

use metadata::registry::TypeId;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `BlockBuilder::inherent_extrinsics`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(437), None)
}
