//! Shared items emitted with the native sequence decoders.

/// Types needed by both sequence decoders.
pub(crate) const IMPORTS: &str = "use scale::compact::CompactError;
use scale::sequence;
";
/// Types used when a result's elements must be walked.
pub(crate) const REGISTRY_IMPORTS: &str = "use metadata::registry::TypeId;
use metadata::registry::static_registry::StaticRegistry;
use metadata::value::{WalkError, walk};
";

/// The sequence result and failures shared by both decoders (before optional `Item`).
pub(crate) const OUTPUT_BEFORE_ITEM: &str =
    "/// The validated encoded elements of a sequence or array.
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
";

/// The additional failure when an admitted variant reader is emitted.
pub(crate) const ITEM_ERROR: &str = "    /// The tag or a fixed payload field is malformed.
    Item(DecodeError),
";

/// The remaining variants of `SequenceError` after optional `Item`.
pub(crate) const OUTPUT_AFTER_ITEM: &str = "    /// The compact sequence count cannot be decoded.
    Length(CompactError),
    /// More bytes follow the sequence.
    UnexpectedTrailingBytes,
    /// The value's contents or extent differ from its admitted definition.
    Value(WalkError),
}
";

/// The byte-sequence decoder, admitted only when every byte is valid at its depth.
pub(crate) const BYTE_SEQUENCE: &str = "
/// Decodes the complete byte sequence and borrows its elements.
pub(crate) fn decode_bytes(input: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    let (encoded, rest) = sequence::decode_bytes(input).map_err(SequenceError::Bytes)?;
    if !rest.is_empty() {
        return Err(SequenceError::UnexpectedTrailingBytes);
    }
    Ok(DecodedSequence { length: encoded.len(), encoded })
}
";

/// The counted sequence decoder shared by admitted variant readers.
pub(crate) const VARIANT_SEQUENCE: &str = "
/// Verifies all the encoded elements and borrows their complete payload.
pub(crate) fn decode_variants<'input, F: Fn(&'input [u8]) -> Result<&'input [u8], SequenceError>>(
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
";

/// The decoder for non-byte elements and arrays.
pub(crate) const WALK: &str = "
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
";

/// The span reader used by sequence fields of generated records.
pub(crate) const FIELD: &str = "
/// Borrows the counted items and returns their suffix.
pub(crate) fn read_field<'input>(
    input: &'input [u8],
    registry: &StaticRegistry<'_>,
    root: TypeId,
    level: u8,
) -> Result<(DecodedSequence<'input>, &'input [u8]), DecodeError> {
    let depth = Depth::try_from_level(level).map_err(|_failure| DecodeError::Metadata(WalkError::NestingTooDeep))?;
    let (length, items) = sequence::decode_length(input).map_err(DecodeError::Compact)?;
    let (_, rest) = walk::decode_at_depth(registry, root, input, depth).map_err(DecodeError::Metadata)?;
    let malformed = DecodeError::Metadata(WalkError::Malformed);
    let extent = items.len().checked_sub(rest.len()).ok_or(malformed)?;
    let encoded = items.get(..extent).ok_or(malformed)?;
    Ok((DecodedSequence { length, encoded }, rest))
}
";

/// The decoder of a byte sequence under a metadata option.
pub(crate) const OPTIONAL_BYTES: &str = "
/// Decodes the whole option and borrows its bytes when present.
pub(crate) fn decode_optional_bytes(input: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    match input {
        [0] => Ok(None),
        [0, ..] => Err(SequenceError::UnexpectedTrailingBytes),
        [1, rest @ ..] => decode_bytes(rest).map(Some),
        _ => Err(SequenceError::Item(DecodeError::InvalidTag)),
    }
}
";

/// The tag and its initialized alignment bytes.
pub(crate) const OPTIONAL_VIEW_START: &str = "
/// The C result of decoding an optional sequence.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The SCALE variant tag.
    pub kind: u8,
    /// The initialized bytes before the aligned cursor.
    pub padding: [u8; size_of::<usize>() - 1],
    /// The cursor of the present value.
    pub value: ";

/// Pins the C layout of an optional single cursor.
pub(crate) const OPTIONAL_VIEW_END: &str = ",
}

const _: () = assert!(
    size_of::<View>() == 6 * size_of::<usize>()
        && align_of::<View>() == align_of::<usize>()
        && core::mem::offset_of!(View, value) == size_of::<usize>(),
    \"the option tag and its cursor\",
);

";
