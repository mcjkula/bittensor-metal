//! The operation `ConvertTransactionRuntimeApi::convert_transaction`.

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `ConvertTransactionRuntimeApi::convert_transaction`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
