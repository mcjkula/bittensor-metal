//! Compact JSON writer for benchmark measurements, with no external dependencies.

use std::io::Write;

use crate::error::BenchError;

/// Deepest nesting of arrays and objects that [`write_document`] accepts.
const MAX_NESTING: u8 = 16;

/// Lowest ASCII character written without an escape.
const PRINTABLE_FIRST: char = ' ';

/// Highest ASCII character written without an escape.
const PRINTABLE_LAST: char = '~';

/// Most UTF-16 code units produced for one character.
const MAX_UTF16_UNITS: usize = 2;

/// A JSON value emitted by the benchmark binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Json {
    /// JSON `null`.
    Null,
    /// JSON boolean.
    Bool(bool),
    /// Non-negative integer.
    Unsigned(u64),
    /// UTF-8 string.
    Text(String),
    /// Ordered JSON array.
    Array(Vec<Self>),
    /// Ordered JSON object.
    Object(Vec<(&'static str, Self)>),
}

/// Current nesting level of JSON serialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Depth {
    /// Enclosing containers around the current value.
    level: u8,
}

impl Depth {
    /// Document root nesting level.
    const ROOT: Self = Self { level: 0 };

    /// Returns one level deeper, or `None` past [`MAX_NESTING`].
    const fn descend(self) -> Option<Self> {
        if self.level >= MAX_NESTING {
            return None;
        }
        match self.level.checked_add(1) {
            Some(level) => Some(Self { level }),
            None => None,
        }
    }
}

/// Writes `value` followed by a trailing newline to `sink`.
pub(crate) fn write_document<W: Write>(sink: &mut W, value: &Json) -> Result<(), BenchError> {
    write_value(sink, value, Depth::ROOT)?;
    sink.write_all(b"\n").map_err(BenchError::Output)
}

/// Writes `value` at `depth` to `sink`.
fn write_value<W: Write>(sink: &mut W, value: &Json, depth: Depth) -> Result<(), BenchError> {
    match value {
        Json::Null => sink.write_all(b"null").map_err(BenchError::Output),
        Json::Bool(flag) => {
            let text = if *flag { b"true".as_slice() } else { b"false".as_slice() };
            sink.write_all(text).map_err(BenchError::Output)
        }
        Json::Unsigned(number) => write!(sink, "{number}").map_err(BenchError::Output),
        Json::Text(text) => write_text(sink, text),
        Json::Array(items) => write_array(sink, items, depth),
        Json::Object(members) => write_object(sink, members, depth),
    }
}

/// Writes a JSON array at `depth`.
fn write_array<W: Write>(sink: &mut W, items: &[Json], depth: Depth) -> Result<(), BenchError> {
    let inner = depth.descend().ok_or(BenchError::NestingTooDeep)?;
    sink.write_all(b"[").map_err(BenchError::Output)?;
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            sink.write_all(b",").map_err(BenchError::Output)?;
        }
        write_value(sink, item, inner)?;
    }
    sink.write_all(b"]").map_err(BenchError::Output)
}

/// Writes a JSON object at `depth`.
fn write_object<W: Write>(
    sink: &mut W,
    members: &[(&'static str, Json)],
    depth: Depth,
) -> Result<(), BenchError> {
    let inner = depth.descend().ok_or(BenchError::NestingTooDeep)?;
    sink.write_all(b"{").map_err(BenchError::Output)?;
    for (index, (key, member)) in members.iter().enumerate() {
        if index > 0 {
            sink.write_all(b",").map_err(BenchError::Output)?;
        }
        write_text(sink, key)?;
        sink.write_all(b":").map_err(BenchError::Output)?;
        write_value(sink, member, inner)?;
    }
    sink.write_all(b"}").map_err(BenchError::Output)
}

/// Writes a JSON-escaped string literal to `sink`.
fn write_text<W: Write>(sink: &mut W, text: &str) -> Result<(), BenchError> {
    sink.write_all(b"\"").map_err(BenchError::Output)?;
    let mut units = [0_u16; MAX_UTF16_UNITS];
    for symbol in text.chars() {
        match symbol {
            '"' => sink.write_all(b"\\\"").map_err(BenchError::Output)?,
            '\\' => sink.write_all(b"\\\\").map_err(BenchError::Output)?,
            '\n' => sink.write_all(b"\\n").map_err(BenchError::Output)?,
            '\r' => sink.write_all(b"\\r").map_err(BenchError::Output)?,
            '\t' => sink.write_all(b"\\t").map_err(BenchError::Output)?,
            '\u{08}' => sink.write_all(b"\\b").map_err(BenchError::Output)?,
            '\u{0C}' => sink.write_all(b"\\f").map_err(BenchError::Output)?,
            PRINTABLE_FIRST..=PRINTABLE_LAST => {
                write!(sink, "{symbol}").map_err(BenchError::Output)?;
            }
            _ => {
                for unit in symbol.encode_utf16(&mut units) {
                    write!(sink, "\\u{unit:04x}").map_err(BenchError::Output)?;
                }
            }
        }
    }
    sink.write_all(b"\"").map_err(BenchError::Output)
}

/// Converts an optional `usize` into a JSON unsigned integer or `null`.
pub(crate) fn optional_usize(value: Option<usize>) -> Json {
    match value {
        Some(number) => Json::Unsigned(u64::try_from(number).unwrap_or(u64::MAX)),
        None => Json::Null,
    }
}

/// Converts an optional string slice into a JSON string or `null`.
pub(crate) fn optional_str(value: Option<&str>) -> Json {
    match value {
        Some(text) => Json::Text(String::from(text)),
        None => Json::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_document_serializes_objects_arrays_and_primitives() {
        let value = Json::Object(vec![
            ("flag", Json::Bool(true)),
            ("missing", Json::Null),
            ("count", Json::Unsigned(42)),
            ("items", Json::Array(vec![Json::Text(String::from("a\"b"))])),
        ]);
        let mut output = Vec::new();
        write_document(&mut output, &value).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "{\"flag\":true,\"missing\":null,\"count\":42,\"items\":[\"a\\\"b\"]}\n"
        );
    }

    #[test]
    fn write_document_rejects_excessive_nesting() {
        let mut value = Json::Null;
        for _ in 0..=MAX_NESTING {
            value = Json::Array(vec![value]);
        }
        let mut output = Vec::new();
        assert!(matches!(write_document(&mut output, &value), Err(BenchError::NestingTooDeep)));
    }
}
