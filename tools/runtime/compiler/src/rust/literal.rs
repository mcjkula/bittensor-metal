//! Values decoded at generation: the encoded bytes of a constant read through the fixed layout
//! of its type, for the renderer to write as a Rust literal.
use metadata::depth::Depth;
use scale::primitive::{self, PrimitiveError};

use crate::header::layout::Scalar;
use crate::rust::layout::{Element, Layouts};
use crate::rust::{self, RenderError};
use crate::{cast, growth};

/// One decoded value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Literal {
    /// An unsigned scalar, a `bool` byte or a `char` as its `u32`.
    Unsigned(u64),
    /// A signed scalar.
    Signed(i64),
    /// An array of bytes.
    Bytes(Vec<u8>),
    /// An array of other values.
    Array(Vec<Self>),
    /// A layout, by its index, and the value of each of its fields in order.
    Layout {
        /// The layout's index.
        index: usize,
        /// The value of each field.
        fields: Vec<Self>,
    },
}

/// Decodes the value of `element`, `len` times when it is an array, from the front of
/// `encoded`, and returns it with the rest; the value lies `depth` below the constant's.
pub fn decode<'encoded>(
    layouts: &Layouts,
    element: &Element,
    len: Option<u32>,
    encoded: &'encoded [u8],
    depth: Depth,
) -> Result<(Literal, &'encoded [u8]), RenderError> {
    let Some(count) = len else { return decode_one(layouts, element, encoded, depth) };
    if *element == Element::Scalar(Scalar::U8) {
        let (bytes, rest) = encoded
            .split_at_checked(cast::widen_u32_to_usize(count))
            .ok_or(RenderError::Malformed)?;
        return Ok((Literal::Bytes(Vec::from(bytes)), rest));
    }
    let mut values = growth::with_room(cast::widen_u32_to_usize(count), rust::MAX_ITEMS)
        .map_err(RenderError::Growth)?;
    let mut rest = encoded;
    for _ in 0..count {
        let (value, after) = decode_one(layouts, element, rest, depth)?;
        growth::push(&mut values, value, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        rest = after;
    }
    Ok((Literal::Array(values), rest))
}

/// Decodes one value of `element` from the front of `encoded`, `depth` below the constant's.
fn decode_one<'encoded>(
    layouts: &Layouts,
    element: &Element,
    encoded: &'encoded [u8],
    depth: Depth,
) -> Result<(Literal, &'encoded [u8]), RenderError> {
    match *element {
        Element::Scalar(scalar) => scalar_value(scalar, encoded),
        Element::Layout(index) => {
            let layout = layouts.get(index)?;
            let mut fields = Vec::new();
            let mut rest = encoded;
            let below = depth.descend().map_err(rust::too_deep)?;
            for field in &layout.fields {
                let (value, after) = decode(layouts, &field.element, field.len, rest, below)?;
                growth::push(&mut fields, value, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
                rest = after;
            }
            Ok((Literal::Layout { index, fields }, rest))
        }
    }
}

/// Decodes one scalar from the front of `encoded`.
fn scalar_value(scalar: Scalar, encoded: &[u8]) -> Result<(Literal, &[u8]), RenderError> {
    let decoded = match scalar {
        Scalar::Bool => {
            let (byte, rest) = primitive::decode::<u8>(encoded).map_err(malformed)?;
            if primitive::bool_from_byte(byte).is_none() {
                return Err(RenderError::Malformed);
            }
            (Literal::Unsigned(u64::from(byte)), rest)
        }
        Scalar::Char => {
            let (value, rest) = primitive::decode::<u32>(encoded).map_err(malformed)?;
            if char::from_u32(value).is_none() {
                return Err(RenderError::Malformed);
            }
            (Literal::Unsigned(u64::from(value)), rest)
        }
        Scalar::U8 => unsigned::<u8>(encoded)?,
        Scalar::U16 => unsigned::<u16>(encoded)?,
        Scalar::U32 => unsigned::<u32>(encoded)?,
        Scalar::U64 => unsigned::<u64>(encoded)?,
        Scalar::I8 => signed::<i8>(encoded)?,
        Scalar::I16 => signed::<i16>(encoded)?,
        Scalar::I32 => signed::<i32>(encoded)?,
        Scalar::I64 => signed::<i64>(encoded)?,
    };
    Ok(decoded)
}

/// Decodes one unsigned integer from the front of `encoded`.
fn unsigned<T: primitive::Primitive>(encoded: &[u8]) -> Result<(Literal, &[u8]), RenderError>
where
    u64: From<T>,
{
    let (value, rest) = primitive::decode::<T>(encoded).map_err(malformed)?;
    Ok((Literal::Unsigned(u64::from(value)), rest))
}

/// Decodes one signed integer from the front of `encoded`.
fn signed<T: primitive::Primitive>(encoded: &[u8]) -> Result<(Literal, &[u8]), RenderError>
where
    i64: From<T>,
{
    let (value, rest) = primitive::decode::<T>(encoded).map_err(malformed)?;
    Ok((Literal::Signed(i64::from(value)), rest))
}

/// Maps bytes that end inside a scalar to a malformed constant.
const fn malformed(_: PrimitiveError) -> RenderError {
    RenderError::Malformed
}

/// Formats exactly the admitted tags of an arm as runs of consecutive indices.
pub(crate) fn tag_pattern(tags: &[u8]) -> Result<String, RenderError> {
    let mut ordered = Vec::from(tags);
    ordered.sort_unstable();
    let mut parts = Vec::new();
    for run in ordered.chunk_by(|&left, &right| left.checked_add(1) == Some(right)) {
        let part = match run {
            [tag] => format!("{tag}"),
            [first, .., last] => format!("{first}..={last}"),
            [] => return Err(RenderError::Malformed),
        };
        growth::push(&mut parts, part, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(parts.join(" | "))
}
