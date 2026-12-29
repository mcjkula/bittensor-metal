//! Encoding values the metadata directs: a value of a type, the arguments of a call, the parts
//! of a storage key, or the parameters of a runtime API method or view function.
//!
//! An [`EncoderCursor`](cursor::EncoderCursor) takes one value at a time in pre-order, through one of eight typed
//! operations or as an encoded subtree that is validated against the expected type.

use core::error::Error;
use core::{fmt, str};

use bittensor_scale::sequence::{self, SequenceEncodeError};
use bittensor_scale::{compact, output, primitive};

use crate::cursor::Shape;
use crate::decode::QueryError;
use crate::registry::Primitive;
use crate::registry::bits::{self, BitSequenceFormat};
use crate::value::{self, BitSequenceInput, Compact, CompactKind, Scalar, WalkError};

pub mod cursor;
mod position;
mod source;

/// A value to encode: an aggregate, with the variant index of an enum, or a leaf with its
/// value.
pub type Input<'bytes> = Shape<'bytes, BitSequenceInput<'bytes>>;

/// Reasons an encoder step fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// An encoded subtree was pushed inside an aggregate.
    ExpectedFieldBoundary,
    /// The encoding was finalized before its last value.
    Incomplete,
    /// The cursor's state is not one an encoder reaches, or the output is not the one it was
    /// created for.
    InvalidCursor,
    /// A compact wraps no compact-encodable integer.
    InvalidField,
    /// The value is not one of the expected type.
    InvalidValue,
    /// A length does not fit the encoding or the address space.
    LengthOverflow,
    /// The metadata is malformed.
    Malformed,
    /// The value nests deeper than the nesting limit.
    NestingTooDeep,
    /// The output buffer is shorter than the required length.
    OutputTooSmall {
        /// Bytes required by this step.
        required: usize,
    },
    /// The runtime API has no such method.
    UnknownApiMethod,
    /// The pallet has no such call.
    UnknownCall,
    /// The pallet has no such storage entry.
    UnknownStorageEntry,
    /// A type id names no type of the registry.
    UnknownType,
    /// The pallet has no such view function.
    UnknownViewFunction,
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ExpectedFieldBoundary => {
                f.write_str("encoded subtree was pushed inside an aggregate")
            }
            Self::Incomplete => f.write_str("encoding was finalized before its last value"),
            Self::InvalidCursor => f.write_str("encoder cursor state or output length is invalid"),
            Self::InvalidField => f.write_str("compact wraps no compact-encodable integer"),
            Self::InvalidValue => f.write_str("value does not match the expected type"),
            Self::LengthOverflow => f.write_str("encoded length overflows the address space"),
            Self::Malformed => f.write_str("metadata is malformed"),
            Self::NestingTooDeep => f.write_str("value nesting exceeds the limit"),
            Self::OutputTooSmall { required } => {
                write!(f, "output buffer is smaller than the required {required} bytes")
            }
            Self::UnknownApiMethod => f.write_str("runtime API has no such method"),
            Self::UnknownCall => f.write_str("pallet has no such call"),
            Self::UnknownStorageEntry => f.write_str("pallet has no such storage entry"),
            Self::UnknownType => f.write_str("type id names no registered type"),
            Self::UnknownViewFunction => f.write_str("pallet has no such view function"),
        }
    }
}

impl Error for EncodeError {}

// laws: unverified -- validates UTF-8 via core::str::from_utf8 without MIR body
/// Returns the length of `value` encoded as the primitive `expected`.
pub fn primitive_len(expected: Primitive, value: &Scalar<'_>) -> Result<usize, EncodeError> {
    let matches = matches!(
        (expected, *value),
        (Primitive::Bool, Scalar::Bool(_))
            | (Primitive::Char, Scalar::Char(_))
            | (Primitive::Str, Scalar::Str(_))
            | (Primitive::U8, Scalar::U8(_))
            | (Primitive::U16, Scalar::U16(_))
            | (Primitive::U32, Scalar::U32(_))
            | (Primitive::U64, Scalar::U64(_))
            | (Primitive::U128, Scalar::U128(_))
            | (Primitive::U256, Scalar::U256(_))
            | (Primitive::I8, Scalar::I8(_))
            | (Primitive::I16, Scalar::I16(_))
            | (Primitive::I32, Scalar::I32(_))
            | (Primitive::I64, Scalar::I64(_))
            | (Primitive::I128, Scalar::I128(_))
            | (Primitive::I256, Scalar::I256(_))
    );
    if !matches {
        return Err(EncodeError::InvalidValue);
    }
    if let Scalar::Str(text) = *value {
        if str::from_utf8(text).is_err() {
            return Err(EncodeError::InvalidValue);
        }
        let Ok(len) = sequence::byte_len::<u8>(text.len()) else {
            return Err(EncodeError::LengthOverflow);
        };
        return Ok(len);
    }
    expected.encoded_len().ok_or(EncodeError::InvalidValue)
}

// laws: unverified -- measures compact integer width via foreign bittensor_scale function
/// Returns the length of `value` encoded as a compact of `primitive`, where `None` is a unit.
pub fn compact_len(primitive: Option<Primitive>, value: &Compact) -> Result<usize, EncodeError> {
    let Ok(kind) = value::compact_kind(primitive) else { return Err(EncodeError::InvalidField) };
    if value.kind != kind {
        return Err(EncodeError::InvalidValue);
    }
    let fits = match kind {
        CompactKind::Unit => {
            return if value.value == 0 { Ok(0) } else { Err(EncodeError::InvalidValue) };
        }
        CompactKind::U8 => u8::try_from(value.value).is_ok(),
        CompactKind::U16 => u16::try_from(value.value).is_ok(),
        CompactKind::U32 => u32::try_from(value.value).is_ok(),
        CompactKind::U64 => u64::try_from(value.value).is_ok(),
        CompactKind::U128 => true,
    };
    if !fits {
        return Err(EncodeError::InvalidValue);
    }
    Ok(compact::byte_len(value.value))
}

// laws: unverified -- indexes slice tail via core::slice::get
/// Returns the length of `value` encoded as a bit sequence of `format`.
pub fn bit_sequence_len(
    format: BitSequenceFormat,
    value: &BitSequenceInput<'_>,
) -> Result<usize, EncodeError> {
    if value.bit_len > bits::MAX_BITS || !format.valid_bytes(value.bit_len, value.bytes) {
        return Err(EncodeError::InvalidValue);
    }
    let prefix = compact::byte_len(u128::from(value.bit_len));
    prefix.checked_add(value.bytes.len()).ok_or(EncodeError::LengthOverflow)
}

// laws: unverified -- validates UTF-8 via core::str::from_utf8 without MIR body
/// Encodes `value` as the primitive `expected` and returns its length, or fails with
/// [`EncodeError::OutputTooSmall`] without writing when `output` is shorter.
pub fn encode_primitive(
    expected: Primitive,
    value: &Scalar<'_>,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let size = primitive_len(expected, value)?;
    publish(&Shape::Primitive(*value), size, output)
}

// laws: unverified -- measures compact integer width via foreign bittensor_scale function
/// Encodes `value` as a compact of `primitive` and returns its length, or fails with
/// [`EncodeError::OutputTooSmall`] without writing when `output` is shorter.
pub fn encode_compact(
    primitive: Option<Primitive>,
    value: &Compact,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let size = compact_len(primitive, value)?;
    publish(&Shape::Compact(*value), size, output)
}

// laws: unverified -- indexes slice tail via core::slice::get
/// Encodes `value` as a bit sequence of `format` and returns its length, or fails with
/// [`EncodeError::OutputTooSmall`] without writing when `output` is shorter.
pub fn encode_bit_sequence(
    format: BitSequenceFormat,
    value: &BitSequenceInput<'_>,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let size = bit_sequence_len(format, value)?;
    publish(&Shape::BitSequence(*value), size, output)
}

/// Writes the leaf `value` of `size` bytes into `output`, or fails without writing when `output`
/// is shorter than `size`.
fn publish(value: &Input<'_>, size: usize, output: &mut [u8]) -> Result<usize, EncodeError> {
    let Some(slot) = output.get_mut(..size) else {
        return Err(EncodeError::OutputTooSmall { required: size });
    };
    let _: usize = write(value, 0, slot)?;
    Ok(size)
}

/// Writes `value`, which a size check admitted with `child_count` children, to `output`, and
/// returns the bytes written.
pub(crate) fn write(
    value: &Input<'_>,
    child_count: usize,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let written = match *value {
        Shape::Composite | Shape::Array | Shape::Tuple => Ok(0),
        Shape::Variant(index) => primitive::encode_into(index, output),
        Shape::Sequence => compact::encode_into(widened(child_count)?, output),
        Shape::Primitive(scalar) => return write_scalar(&scalar, output),
        Shape::Compact(compact) => {
            if compact.kind == CompactKind::Unit {
                Ok(0)
            } else {
                compact::encode_into(compact.value, output)
            }
        }
        Shape::BitSequence(bits) => {
            let prefix = compact::encode_into(u128::from(bits.bit_len), output).map_err(short)?;
            return copy_at(bits.bytes, prefix, output);
        }
    };
    written.map_err(short)
}

/// Writes one primitive.
fn write_scalar(scalar: &Scalar<'_>, output: &mut [u8]) -> Result<usize, EncodeError> {
    let written = match *scalar {
        Scalar::Bool(flag) => primitive::encode_into(u8::from(flag), output),
        Scalar::Str(text) => return sequence::encode_bytes_into(text, output).map_err(unwritten),
        Scalar::Char(character) => primitive::encode_into(u32::from(character), output),
        Scalar::U8(number) => primitive::encode_into(number, output),
        Scalar::U16(number) => primitive::encode_into(number, output),
        Scalar::U32(number) => primitive::encode_into(number, output),
        Scalar::U64(number) => primitive::encode_into(number, output),
        Scalar::U128(bytes) | Scalar::I128(bytes) => primitive::encode_into(bytes, output),
        Scalar::U256(bytes) | Scalar::I256(bytes) => primitive::encode_into(bytes, output),
        Scalar::I8(number) => primitive::encode_into(number, output),
        Scalar::I16(number) => primitive::encode_into(number, output),
        Scalar::I32(number) => primitive::encode_into(number, output),
        Scalar::I64(number) => primitive::encode_into(number, output),
    };
    written.map_err(short)
}

/// Moves the `len` bytes at `source` down to `destination`, which is not after it, and returns
/// their new end.
pub(crate) fn move_down(
    source: usize,
    destination: usize,
    len: usize,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let source_end = source.checked_add(len).ok_or(EncodeError::LengthOverflow)?;
    let Some(tail) = output.get_mut(destination..source_end) else {
        return Err(EncodeError::Malformed);
    };
    let gap = source.saturating_sub(destination);
    for index in 0..len {
        let Some(&byte) = tail.get(index.saturating_add(gap)) else {
            return Err(EncodeError::Malformed);
        };
        let Some(slot) = tail.get_mut(index) else { return Err(EncodeError::Malformed) };
        *slot = byte;
    }
    Ok(destination.saturating_add(len))
}

/// Copies `bytes` to `output` at `offset` and returns the end.
pub(crate) fn copy_at(
    bytes: &[u8],
    offset: usize,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let end = offset.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
    let Some(slot) = output.get_mut(offset..end) else { return Err(EncodeError::LengthOverflow) };
    // reason: `slot` was cut to the length of `bytes` just above.
    for (byte, &source) in slot.iter_mut().zip(bytes) {
        *byte = source;
    }
    Ok(end)
}

/// Widens a child count for its compact prefix.
fn widened(count: usize) -> Result<u128, EncodeError> {
    let Ok(wide) = u128::try_from(count) else { return Err(EncodeError::LengthOverflow) };
    Ok(wide)
}

/// Maps a short output to a length overflow.
const fn short(_: output::EncodeError) -> EncodeError {
    EncodeError::LengthOverflow
}

/// Maps a string that cannot be written to a length overflow.
const fn unwritten(_: SequenceEncodeError) -> EncodeError {
    EncodeError::LengthOverflow
}

/// Maps a failed lookup to a failed step.
pub(crate) const fn looked_up(failure: QueryError) -> EncodeError {
    match failure {
        QueryError::Malformed => EncodeError::Malformed,
        QueryError::UnknownType => EncodeError::UnknownType,
    }
}

/// Maps a failed walk to a failed step.
pub(crate) const fn walked(failure: WalkError) -> EncodeError {
    match failure {
        WalkError::Malformed => EncodeError::Malformed,
        WalkError::UnknownType => EncodeError::UnknownType,
        WalkError::InvalidField => EncodeError::InvalidField,
        WalkError::NestingTooDeep => EncodeError::NestingTooDeep,
    }
}
