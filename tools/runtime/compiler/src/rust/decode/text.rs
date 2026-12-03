//! The decoding operations shared by generated fixed layouts.

/// The text of the fixed decoding module.
pub(crate) const FIXED: &str = "
use scale::compact::CompactError;
use scale::primitive::{self, Primitive, PrimitiveError};

/// Reasons a fixed value cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The compact is invalid or truncated.
    Compact(CompactError),
    /// A boolean byte holds neither 0 nor 1.
    InvalidBool,
    /// A character is not a Unicode scalar value.
    InvalidChar,
    /// No variant has the encoded tag.
    InvalidTag,
    /// A string field is not UTF-8.
    InvalidUtf8,
    /// A sequence field does not match its admitted metadata definition.
    Metadata(metadata::value::WalkError),
    /// The input ends inside a value.
    Primitive(PrimitiveError),
    /// Bytes follow the value.
    UnexpectedTrailingBytes,
}

/// Reads a fixed-width integer from the front of `input`.
pub fn scalar<T: Primitive>(input: &[u8]) -> Result<(T, &[u8]), DecodeError> {
    primitive::decode(input).map_err(DecodeError::Primitive)
}

/// Reads a SCALE boolean as its byte from the front of `input`.
pub fn boolean(input: &[u8]) -> Result<(u8, &[u8]), DecodeError> {
    let (byte, rest) = scalar(input)?;
    let _: bool = primitive::bool_from_byte(byte).ok_or(DecodeError::InvalidBool)?;
    Ok((byte, rest))
}

/// Reads a SCALE character as its code point from the front of `input`.
pub fn character(input: &[u8]) -> Result<(u32, &[u8]), DecodeError> {
    let (code, rest) = scalar(input)?;
    let _: char = char::from_u32(code).ok_or(DecodeError::InvalidChar)?;
    Ok((code, rest))
}

";

/// Reads the fixed items of an array.
pub(crate) const ARRAY: &str =
    "/// Replaces the items of `values` with successive values read from `input`.
pub(crate) fn array<T, F: Fn(&[u8]) -> Result<(T, &[u8]), DecodeError>, const LENGTH: usize>(
    input: &[u8],
    decode: F,
    mut values: [T; LENGTH],
) -> Result<([T; LENGTH], &[u8]), DecodeError> {
    let mut rest = input;
    for value in &mut values {
        let (decoded, after) = decode(rest)?;
        *value = decoded;
        rest = after;
    }
    Ok((values, rest))
}
";

/// The shared whole-input scalar decoder.
pub(crate) const COMPLETE: &str = "
/// Reads the whole of `input` as one value.
pub(crate) fn complete<'input, T, F: FnOnce(&'input [u8]) -> Result<(T, &'input [u8]), DecodeError>>(
    input: &'input [u8],
    read: F,
) -> Result<T, DecodeError> {
    let (value, rest) = read(input)?;
    if !rest.is_empty() {
        return Err(DecodeError::UnexpectedTrailingBytes);
    }
    Ok(value)
}
";

/// The shared whole-input unit decoder.
pub(crate) const UNIT: &str = "
/// A successfully decoded unit value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedUnit(());

/// Reads the empty encoding of the unit value.
pub(crate) fn unit(input: &[u8]) -> Result<DecodedUnit, DecodeError> {
    if !input.is_empty() {
        return Err(DecodeError::UnexpectedTrailingBytes);
    }
    Ok(DecodedUnit(()))
}
";
