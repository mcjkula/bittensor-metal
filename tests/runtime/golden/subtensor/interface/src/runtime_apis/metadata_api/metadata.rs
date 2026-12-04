//! The runtime API method `Metadata::metadata`.

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes the complete result of `Metadata::metadata`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
