//! Decoding failures of borrowed results.

pub mod frame_system_limits_block_weights_per_class;
pub mod system_block_weight;

use scale::sequence::{SequenceError, StrError};

use crate::{fixed, sequence};

/// Reasons the encoding of a borrowed result was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// A byte sequence is malformed.
    Bytes(SequenceError),
    /// A compact field is malformed.
    Compact(scale::compact::CompactError),
    /// A fixed field is malformed.
    Fixed(fixed::DecodeError),
    /// A counted field is malformed.
    Items(sequence::DecodeError<fixed::DecodeError>),
    /// A UTF-8 field is malformed.
    Text(StrError),
    /// Bytes follow the final field.
    UnexpectedTrailingBytes,
}

/// Reads one byte field and returns its remaining input.
// reason: sharing the prefix reader removes at least 1090 text bytes from the isolated M33 identity links.
#[inline(never)]
pub(crate) fn read_bytes(input: &[u8]) -> Result<(&[u8], &[u8]), SequenceError> {
    scale::sequence::decode_bytes(input)
}
