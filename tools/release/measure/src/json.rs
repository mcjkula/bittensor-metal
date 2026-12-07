//! JSON as Python writes it with `json.dumps(value, indent=2)`: members in insertion order, two
//! spaces per level, `": "` after a key, and every character outside printable ASCII escaped.

use std::io;

use crate::RunError;

/// Spaces of indentation per level of nesting.
const INDENT: &str = "  ";

/// Deepest nesting of arrays and objects that [`write_document`] writes.
const MAX_NESTING: u8 = 16;

/// Lowest character that Python writes without an escape.
const PRINTABLE_FIRST: char = ' ';

/// Highest character that Python writes without an escape.
const PRINTABLE_LAST: char = '~';

/// Most UTF-16 code units of one character.
const MAX_UTF16_UNITS: usize = 2;

/// A JSON value of the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Json {
    /// An array of values.
    Array(Vec<Self>),
    /// A Python `int`.
    Integer(i128),
    /// An object, its members in insertion order.
    Object(Members),
    /// A Python `str`.
    Text(String),
}

/// The members of an object, in insertion order.
pub(crate) type Members = Vec<(String, Json)>;

/// The nesting level of a value, and the budget of the levels below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Depth {
    /// Arrays and objects that enclose the value.
    level: u8,
}

impl Depth {
    /// The level of the document itself.
    const ROOT: Self = Self { level: 0 };

    /// The level of a value inside this one, or `None` when it would exceed [`MAX_NESTING`].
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

/// Writes `value` and a line feed to `sink`, as Python's `print(json.dumps(value, indent=2))`.
pub(crate) fn write_document<W: io::Write>(sink: &mut W, value: &Json) -> Result<(), RunError> {
    write_value(sink, value, Depth::ROOT)?;
    sink.write_all(b"\n").map_err(RunError::Output)
}

/// Writes `value`, nested `depth` levels deep, to `sink`.
fn write_value<W: io::Write>(sink: &mut W, value: &Json, depth: Depth) -> Result<(), RunError> {
    match value {
        Json::Array(items) => {
            if items.is_empty() {
                return sink.write_all(b"[]").map_err(RunError::Output);
            }
            let inner = depth.descend().ok_or(RunError::NestingTooDeep)?;
            let mut separator = "[";
            for item in items {
                write_break(sink, separator, inner)?;
                write_value(sink, item, inner)?;
                separator = ",";
            }
            write_break(sink, "", depth)?;
            sink.write_all(b"]").map_err(RunError::Output)
        }
        Json::Integer(number) => write!(sink, "{number}").map_err(RunError::Output),
        Json::Object(members) => {
            if members.is_empty() {
                return sink.write_all(b"{}").map_err(RunError::Output);
            }
            let inner = depth.descend().ok_or(RunError::NestingTooDeep)?;
            let mut separator = "{";
            for (key, member) in members {
                write_break(sink, separator, inner)?;
                write_text(sink, key).map_err(RunError::Output)?;
                sink.write_all(b": ").map_err(RunError::Output)?;
                write_value(sink, member, inner)?;
                separator = ",";
            }
            write_break(sink, "", depth)?;
            sink.write_all(b"}").map_err(RunError::Output)
        }
        Json::Text(text) => write_text(sink, text).map_err(RunError::Output),
    }
}

/// Writes `separator`, a line feed, and the indentation of `depth`.
fn write_break<W: io::Write>(sink: &mut W, separator: &str, depth: Depth) -> Result<(), RunError> {
    sink.write_all(separator.as_bytes()).map_err(RunError::Output)?;
    sink.write_all(b"\n").map_err(RunError::Output)?;
    for _ in 0..depth.level {
        sink.write_all(INDENT.as_bytes()).map_err(RunError::Output)?;
    }
    Ok(())
}

/// Writes `text` as a JSON string with Python's `ensure_ascii` escapes.
fn write_text<W: io::Write>(sink: &mut W, text: &str) -> io::Result<()> {
    sink.write_all(b"\"")?;
    let mut units = [0_u16; MAX_UTF16_UNITS];
    for symbol in text.chars() {
        match symbol {
            '"' => sink.write_all(b"\\\"")?,
            '\\' => sink.write_all(b"\\\\")?,
            '\n' => sink.write_all(b"\\n")?,
            '\r' => sink.write_all(b"\\r")?,
            '\t' => sink.write_all(b"\\t")?,
            '\u{08}' => sink.write_all(b"\\b")?,
            '\u{0C}' => sink.write_all(b"\\f")?,
            PRINTABLE_FIRST..=PRINTABLE_LAST => write!(sink, "{symbol}")?,
            _ => {
                for unit in symbol.encode_utf16(&mut units) {
                    write!(sink, "\\u{unit:04x}")?;
                }
            }
        }
    }
    sink.write_all(b"\"")
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;

    /// The document of `value` as text.
    fn document(value: &Json) -> String {
        let mut sink: Vec<u8> = Vec::new();
        write_document(&mut sink, value).unwrap();
        String::from_utf8(sink).unwrap()
    }

    /// An object of `members`.
    fn object(entries: Vec<(&str, Json)>) -> Json {
        let mut members: Members = Vec::new();
        members.extend(entries.into_iter().map(|(key, value)| (String::from(key), value)));
        Json::Object(members)
    }

    #[test]
    fn write_document_nests_with_two_spaces() {
        let value = object(vec![
            ("b", Json::Array(vec![Json::Integer(1), Json::Integer(-2)])),
            ("a", object(vec![("c", Json::Text(String::from("d")))])),
            ("e", Json::Array(Vec::new())),
            ("f", object(Vec::new())),
        ]);
        let expected = "{\n  \"b\": [\n    1,\n    -2\n  ],\n  \"a\": {\n    \"c\": \"d\"\n  },\n  \"e\": [],\n  \"f\": {}\n}\n";
        assert_eq!(document(&value), expected);
    }

    #[test]
    fn write_document_escapes_as_python_ensure_ascii() {
        let value = Json::Text(String::from(
            "q\"\\\n\r\t\u{08}\u{0C}\u{01}\u{7F}\u{E9}\u{2028}\u{1F600}~ ",
        ));
        let expected = "\"q\\\"\\\\\\n\\r\\t\\b\\f\\u0001\\u007f\\u00e9\\u2028\\ud83d\\ude00~ \"\n";
        assert_eq!(document(&value), expected);
    }

    #[test]
    fn write_document_rejects_nesting_deeper_than_the_limit() {
        let mut value = Json::Integer(0);
        for _ in 0..=MAX_NESTING {
            value = Json::Array(vec![value]);
        }
        let mut sink: Vec<u8> = Vec::new();
        assert!(matches!(write_document(&mut sink, &value), Err(RunError::NestingTooDeep)));
        let Json::Array(mut items) = value else { panic!("the value is an array") };
        let inner = items.pop().unwrap();
        assert!(matches!(write_document(&mut sink, &inner), Ok(())));
    }

    #[test]
    fn writing_document_into_warmed_sink_makes_zero_allocations() {
        let value = object(vec![
            ("b", Json::Array(vec![Json::Integer(1), Json::Integer(-2)])),
            ("a", object(vec![("c", Json::Text(String::from("q\"\\\n\u{E9}\u{1F600}")))])),
        ]);
        let mut sink: Vec<u8> = Vec::new();
        write_document(&mut sink, &value).unwrap();
        let expected_len = sink.len();
        sink.clear();
        let before = CountingSystem::counts();
        write_document(&mut sink, &value).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(sink.len(), expected_len);
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn write_document_reports_a_sink_that_cannot_be_written() {
        let mut storage = [0_u8; 3];
        let mut sink: &mut [u8] = &mut storage;
        let value = Json::Text(String::from("long"));
        assert!(matches!(write_document(&mut sink, &value), Err(RunError::Output(_))));
    }
}
