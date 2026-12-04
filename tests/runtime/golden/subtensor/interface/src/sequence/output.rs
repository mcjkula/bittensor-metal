//! The decoding of views that hold one sequence.

pub mod item;

use metadata::depth::Depth;
use metadata::registry::TypeId;
use metadata::registry::static_registry::StaticRegistry;
use metadata::value::{WalkError, walk};
use scale::compact::CompactError;
use scale::sequence;

use crate::fixed::DecodeError;

/// The validated encoded elements of a sequence or array.
#[derive(Debug, Clone, Copy)]
pub struct DecodedSequence<'input> {
    /// The number of elements.
    pub length: usize,
    /// The borrowed SCALE payload of the elements.
    pub encoded: &'input [u8],
}

/// Reasons a sequence or its containing value is malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceError {
    /// The byte sequence could not be read.
    Bytes(sequence::SequenceError),
    /// The tag or a fixed payload field is malformed.
    Item(DecodeError),
    /// The compact sequence count cannot be decoded.
    Length(CompactError),
    /// More bytes follow the sequence.
    UnexpectedTrailingBytes,
    /// The value's contents or extent differ from its admitted definition.
    Value(WalkError),
}

/// Decodes the complete byte sequence and borrows its elements.
pub(crate) fn decode_bytes(input: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    let (encoded, rest) = sequence::decode_bytes(input).map_err(SequenceError::Bytes)?;
    if !rest.is_empty() {
        return Err(SequenceError::UnexpectedTrailingBytes);
    }
    Ok(DecodedSequence { length: encoded.len(), encoded })
}

/// Decodes the whole option and borrows its bytes when present.
pub(crate) fn decode_optional_bytes(
    input: &[u8],
) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    match input {
        [0] => Ok(None),
        [0, ..] => Err(SequenceError::UnexpectedTrailingBytes),
        [1, rest @ ..] => decode_bytes(rest).map(Some),
        _ => Err(SequenceError::Item(DecodeError::InvalidTag)),
    }
}

/// Verifies all the encoded elements and borrows their complete payload.
pub(crate) fn decode_variants<
    'input,
    F: Fn(&'input [u8]) -> Result<&'input [u8], SequenceError>,
>(
    input: &'input [u8],
    read: F,
) -> Result<DecodedSequence<'input>, SequenceError> {
    let (length, encoded) = sequence::decode_length(input).map_err(SequenceError::Length)?;
    let rest = crate::sequence::skip_items(encoded, length, read)?;
    if !rest.is_empty() {
        return Err(SequenceError::UnexpectedTrailingBytes);
    }
    Ok(DecodedSequence { length, encoded })
}

/// Decodes a sequence or array and checks the entire source value at its root depth.
pub(crate) fn decode<'input>(
    input: &'input [u8],
    registry: &StaticRegistry<'_>,
    root: TypeId,
    length: Option<usize>,
) -> Result<DecodedSequence<'input>, SequenceError> {
    let (length, encoded) = match length {
        Some(length) => (length, input),
        None => sequence::decode_length(input).map_err(SequenceError::Length)?,
    };
    walk::validate(registry, root, input).map_err(SequenceError::Value)?;
    Ok(DecodedSequence { length, encoded })
}

/// Borrows the counted items and returns their suffix.
pub(crate) fn read_field<'input>(
    input: &'input [u8],
    registry: &StaticRegistry<'_>,
    root: TypeId,
    level: u8,
) -> Result<(DecodedSequence<'input>, &'input [u8]), DecodeError> {
    let depth = Depth::try_from_level(level)
        .map_err(|_failure| DecodeError::Metadata(WalkError::NestingTooDeep))?;
    let (length, items) = sequence::decode_length(input).map_err(DecodeError::Compact)?;
    let (_, rest) =
        walk::decode_at_depth(registry, root, input, depth).map_err(DecodeError::Metadata)?;
    let malformed = DecodeError::Metadata(WalkError::Malformed);
    let extent = items.len().checked_sub(rest.len()).ok_or(malformed)?;
    let encoded = items.get(..extent).ok_or(malformed)?;
    Ok((DecodedSequence { length, encoded }, rest))
}
