//! Writes JSON values as Python's `json.dumps` writes them.
//!
//! Every character outside printable ASCII is escaped, as with
//! `ensure_ascii`, floats are written as `float.__repr__` writes them, and
//! the three layouts are those of `indent=2`, of `separators=(",", ":")` and
//! of the default separators.

use std::io::{self, Write as _};

use crate::value::{Json, Member};

/// Deepest nesting of arrays and objects written.
pub(crate) const MAX_DEPTH: usize = 1024;

/// Least decimal exponent `float.__repr__` writes without an exponent.
const MIN_FIXED_EXPONENT: i64 = -4;

/// Greatest decimal exponent `float.__repr__` writes without an exponent.
const MAX_FIXED_EXPONENT: i64 = 15;

/// Bytes that hold the shortest exponent notation of every `f64`, which is
/// at most 24 bytes long: a sign, 17 digits, a point, `e`, a sign and three
/// digits.
const FLOAT_TEXT_BYTES: usize = 32;

/// Most significant digits of the shortest form of an `f64`.
const MAX_FLOAT_DIGITS: usize = 17;

/// Spaces of one level of indentation.
const INDENT: &[u8] = b"  ";

/// Least code unit written as itself: the space.
const PRINTABLE_START: u8 = 0x20;

/// Least code unit after printable ASCII: delete.
const PRINTABLE_END: u8 = 0x7F;

/// Radix of the exponent.
const DECIMAL_RADIX: u32 = 10;

/// The layout of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
    /// `separators=(",", ":")`: no whitespace.
    Compact,
    /// `indent=2`: one member or item per line.
    Indented,
    /// The default separators `", "` and `": "` on one line.
    Spaced,
}

/// Reasons a value is not written.
#[derive(Debug)]
pub(crate) enum WriteError {
    /// Arrays and objects nest deeper than [`MAX_DEPTH`].
    NestingTooDeep,
    /// The output refused the text.
    Output(io::Error),
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: &WriteError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        WriteError::NestingTooDeep => {
            diagnostics.write_all(b"arrays and objects nest too deep to write")
        }
        WriteError::Output(source) => {
            write!(diagnostics, "cannot write the JSON text: {source}")
        }
    }
}

/// The shortest decimal digits of a finite float and the place of its
/// point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Decimal {
    /// Number of digits in `digits`, at most [`MAX_FLOAT_DIGITS`].
    count: u8,
    /// The significant digits, as ASCII.
    digits: [u8; MAX_FLOAT_DIGITS],
    /// The power of ten of the first digit.
    exponent: i64,
    /// Whether the sign is negative.
    negative: bool,
}

impl Decimal {
    /// Reads the digits from the exponent notation that `core::fmt` writes
    /// for `{:e}`, such as `-1.25e-7`.
    fn read(text: &[u8]) -> Self {
        let mut decimal =
            Self { count: 0, digits: [b'0'; MAX_FLOAT_DIGITS], exponent: 0, negative: false };
        let mut in_exponent = false;
        let mut exponent_negative = false;
        for &byte in text {
            let digit = char::from(byte).to_digit(DECIMAL_RADIX);
            match (byte, digit) {
                (b'-', _) if in_exponent => exponent_negative = true,
                (b'-', _) => decimal.negative = true,
                (b'e', _) => in_exponent = true,
                (_, Some(value)) if in_exponent => {
                    decimal.exponent = decimal
                        .exponent
                        .saturating_mul(i64::from(DECIMAL_RADIX))
                        .saturating_add(i64::from(value));
                }
                (_, Some(_)) => decimal.push_digit(byte),
                (_, None) => {}
            }
        }
        if exponent_negative {
            decimal.exponent = decimal.exponent.saturating_neg();
        }
        decimal
    }

    /// Appends one significant digit.
    fn push_digit(&mut self, digit: u8) {
        if let Some(slot) = self.digits.get_mut(usize::from(self.count)) {
            *slot = digit;
            self.count = self.count.saturating_add(1);
        }
    }

    /// Returns the significant digits.
    fn significant(&self) -> impl Iterator<Item = &u8> {
        self.digits.iter().take(usize::from(self.count))
    }
}

/// The output and the layout of one call to [`write()`].
#[derive(Debug)]
struct Writer<'output, W> {
    /// The layout of the text.
    layout: Layout,
    /// Where the text goes.
    output: &'output mut W,
}

impl<W: io::Write> Writer<'_, W> {
    /// Writes `bytes`.
    fn bytes(&mut self, bytes: &[u8]) -> Result<(), WriteError> {
        self.output.write_all(bytes).map_err(WriteError::Output)
    }

    /// Writes one value at nesting `depth`.
    fn value(&mut self, value: &Json, depth: usize) -> Result<(), WriteError> {
        match value {
            Json::Array(items) => self.array(items, depth),
            Json::Boolean(fact) => self.bytes(if *fact { b"true" } else { b"false" }),
            Json::Float(float) => self.float(*float),
            Json::Integer(integer) => write!(self.output, "{integer}").map_err(WriteError::Output),
            Json::Null => self.bytes(b"null"),
            Json::Object(members) => self.object(members, depth),
            Json::String(units) => self.string(units),
        }
    }

    /// Writes an array whose brackets are at nesting `depth`.
    fn array(&mut self, items: &[Json], depth: usize) -> Result<(), WriteError> {
        if items.is_empty() {
            return self.bytes(b"[]");
        }
        let inner = deeper(depth)?;
        self.bytes(b"[")?;
        for (position, item) in items.iter().enumerate() {
            self.separator(position, inner)?;
            self.value(item, inner)?;
        }
        self.close(depth)?;
        self.bytes(b"]")
    }

    /// Writes an object whose braces are at nesting `depth`.
    fn object(&mut self, members: &[Member], depth: usize) -> Result<(), WriteError> {
        if members.is_empty() {
            return self.bytes(b"{}");
        }
        let inner = deeper(depth)?;
        self.bytes(b"{")?;
        for (position, member) in members.iter().enumerate() {
            self.separator(position, inner)?;
            self.string(&member.key)?;
            self.bytes(match self.layout {
                Layout::Compact => b":",
                Layout::Indented | Layout::Spaced => b": ",
            })?;
            self.value(&member.value, inner)?;
        }
        self.close(depth)?;
        self.bytes(b"}")
    }

    /// Writes what comes before the item at `position` of a container whose
    /// items are at nesting `depth`.
    fn separator(&mut self, position: usize, depth: usize) -> Result<(), WriteError> {
        let first = position == 0;
        match self.layout {
            Layout::Compact if !first => self.bytes(b","),
            Layout::Spaced if !first => self.bytes(b", "),
            Layout::Compact | Layout::Spaced => Ok(()),
            Layout::Indented => {
                self.bytes(if first { b"\n" } else { b",\n" })?;
                self.indent(depth)
            }
        }
    }

    /// Writes what comes before the closing bracket of a container at
    /// nesting `depth`.
    fn close(&mut self, depth: usize) -> Result<(), WriteError> {
        match self.layout {
            Layout::Compact | Layout::Spaced => Ok(()),
            Layout::Indented => {
                self.bytes(b"\n")?;
                self.indent(depth)
            }
        }
    }

    /// Writes the indentation of nesting `depth`.
    fn indent(&mut self, depth: usize) -> Result<(), WriteError> {
        for _ in 0..depth {
            self.bytes(INDENT)?;
        }
        Ok(())
    }

    /// Writes a string with every character outside printable ASCII escaped.
    fn string(&mut self, units: &[u16]) -> Result<(), WriteError> {
        self.bytes(b"\"")?;
        for &unit in units {
            let byte = u8::try_from(unit).ok();
            match (byte, byte.and_then(short_escape)) {
                (_, Some(escape)) => self.bytes(escape)?,
                (Some(printable @ PRINTABLE_START..PRINTABLE_END), None) => {
                    self.bytes(&[printable])?;
                }
                (Some(_) | None, None) => {
                    write!(self.output, "\\u{unit:04x}").map_err(WriteError::Output)?;
                }
            }
        }
        self.bytes(b"\"")
    }

    /// Writes a float as `float.__repr__` writes it, and the three values
    /// that are not finite as `NaN`, `Infinity` and `-Infinity`.
    fn float(&mut self, float: f64) -> Result<(), WriteError> {
        if float.is_nan() {
            return self.bytes(b"NaN");
        }
        if float.is_infinite() {
            return self.bytes(if float.is_sign_negative() { b"-Infinity" } else { b"Infinity" });
        }
        let mut text = [b' '; FLOAT_TEXT_BYTES];
        let mut free: &mut [u8] = &mut text;
        write!(free, "{float:e}").map_err(WriteError::Output)?;
        let decimal = Decimal::read(text.trim_ascii_end());
        if decimal.negative {
            self.bytes(b"-")?;
        }
        if (MIN_FIXED_EXPONENT..=MAX_FIXED_EXPONENT).contains(&decimal.exponent) {
            return self.fixed(&decimal);
        }
        self.scientific(&decimal)
    }

    /// Writes the digits of `decimal` with a point and without an exponent.
    fn fixed(&mut self, decimal: &Decimal) -> Result<(), WriteError> {
        let count = i64::from(decimal.count);
        let point = decimal.exponent.saturating_add(1);
        if point <= 0 {
            self.bytes(b"0.")?;
            for _ in point..0 {
                self.bytes(b"0")?;
            }
            for &digit in decimal.significant() {
                self.bytes(&[digit])?;
            }
            return Ok(());
        }
        for (place, &digit) in (0_i64..).zip(decimal.significant()) {
            if place == point {
                self.bytes(b".")?;
            }
            self.bytes(&[digit])?;
        }
        if point < count {
            return Ok(());
        }
        for _ in count..point {
            self.bytes(b"0")?;
        }
        self.bytes(b".0")
    }

    /// Writes the digits of `decimal` with an exponent of at least two digits.
    fn scientific(&mut self, decimal: &Decimal) -> Result<(), WriteError> {
        for (place, &digit) in decimal.significant().enumerate() {
            if place == 1 {
                self.bytes(b".")?;
            }
            self.bytes(&[digit])?;
        }
        let sign = if decimal.exponent < 0 { '-' } else { '+' };
        write!(self.output, "e{sign}{:02}", decimal.exponent.unsigned_abs())
            .map_err(WriteError::Output)
    }
}

/// Writes `value` to `output` in `layout`.
pub(crate) fn write<W: io::Write>(
    value: &Json,
    layout: Layout,
    output: &mut W,
) -> Result<(), WriteError> {
    let mut writer = Writer { layout, output };
    writer.value(value, 0)
}

/// Returns the escape Python writes for `unit` with a backslash and one
/// letter, or `None` when it writes none.
const fn short_escape(byte: u8) -> Option<&'static [u8]> {
    match byte {
        b'"' => Some(b"\\\""),
        b'\\' => Some(b"\\\\"),
        b'\n' => Some(b"\\n"),
        b'\r' => Some(b"\\r"),
        b'\t' => Some(b"\\t"),
        b'\x08' => Some(b"\\b"),
        b'\x0C' => Some(b"\\f"),
        _ => None,
    }
}

/// Returns the nesting below `depth`, or an error past [`MAX_DEPTH`].
const fn deeper(depth: usize) -> Result<usize, WriteError> {
    match depth.checked_add(1) {
        Some(inner) if inner <= MAX_DEPTH => Ok(inner),
        Some(_) | None => Err(WriteError::NestingTooDeep),
    }
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;
    use crate::parser;
    use crate::tests::Broken;

    /// Inputs and what Python 3.14.7 `json.dumps(json.loads(input))` writes.
    const SPACED_VECTORS: [(&str, &str); 26] = [
        ("0.0", "0.0"),
        ("-0.0", "-0.0"),
        ("1e-05", "1e-05"),
        ("0.0001", "0.0001"),
        ("0.00012345", "0.00012345"),
        ("1e16", "1e+16"),
        ("1E+16", "1e+16"),
        ("1e15", "1000000000000000.0"),
        ("123456789012345678.0", "1.2345678901234568e+17"),
        ("0.1", "0.1"),
        ("2.5e-07", "2.5e-07"),
        ("1e22", "1e+22"),
        ("1.7976931348623157e308", "1.7976931348623157e+308"),
        ("5e-324", "5e-324"),
        ("NaN", "NaN"),
        ("Infinity", "Infinity"),
        ("-Infinity", "-Infinity"),
        ("9007199254740993.0", "9007199254740992.0"),
        ("100.0", "100.0"),
        ("-1.5e300", "-1.5e+300"),
        ("1e400", "Infinity"),
        ("-0", "0"),
        (
            r#""a\"b\\c\n\r\t\b\f\u0001\u007f\u00e9\ud83d\ude00\udc00 /""#,
            r#""a\"b\\c\n\r\t\b\f\u0001\u007f\u00e9\ud83d\ude00\udc00 /""#,
        ),
        ("\"\u{e9}\u{20ac}\"", r#""\u00e9\u20ac""#),
        (r#"{"a": [1, 2], "b": {}, "c": [], "a": true}"#, r#"{"a": true, "b": {}, "c": []}"#),
        (r#"[null, false, {"x": {"y": [1.5]}}]"#, r#"[null, false, {"x": {"y": [1.5]}}]"#),
    ];

    /// Writes the value of the JSON `text` with `layout`.
    fn rendered(text: &str, layout: Layout) -> String {
        let value = parser::parse(text.as_bytes()).unwrap();
        let mut output = Vec::new();
        write(&value, layout, &mut output).unwrap();
        String::from_utf8(output).unwrap()
    }

    /// Returns zero nested in `depth` arrays.
    fn nested(depth: usize) -> Json {
        let mut value = Json::Integer(0);
        for _ in 0..depth {
            value = Json::Array(vec![value]);
        }
        value
    }

    #[test]
    fn write_matches_python_with_the_default_separators() {
        for (input, expected) in SPACED_VECTORS {
            assert_eq!(rendered(input, Layout::Spaced), expected, "{input}");
        }
    }

    #[test]
    fn write_matches_python_with_compact_separators() {
        let text = r#"{"a": [1, 2], "b": {}, "c": [], "a": true}"#;
        assert_eq!(rendered(text, Layout::Compact), r#"{"a":true,"b":{},"c":[]}"#);
    }

    #[test]
    fn write_matches_python_with_an_indent_of_two() {
        let text = r#"[null, false, {"x": {"y": [1.5]}, "e": {}}, []]"#;
        let expected = "[\n  null,\n  false,\n  {\n    \"x\": {\n      \"y\": [\n        1.5\n      ]\n    },\n    \"e\": {}\n  },\n  []\n]";
        assert_eq!(rendered(text, Layout::Indented), expected);
    }

    #[test]
    fn write_accepts_the_deepest_nesting() {
        let mut output = Vec::new();
        write(&nested(MAX_DEPTH), Layout::Compact, &mut output).unwrap();
        assert_eq!(output.len(), 2 * MAX_DEPTH + 1);
    }

    #[test]
    fn write_rejects_nesting_past_the_deepest() {
        let failure = write(&nested(MAX_DEPTH + 1), Layout::Compact, &mut Vec::new()).unwrap_err();
        assert!(matches!(failure, WriteError::NestingTooDeep), "{failure:?}");
    }

    #[test]
    fn writing_json_into_warmed_output_makes_zero_allocations() {
        let value = parser::parse(br#"{"a": [1, 2.5e-7, 1e16, true, null], "b": "q\"\\\n\u00e9"}"#)
            .unwrap();
        let mut output = Vec::new();
        write(&value, Layout::Indented, &mut output).unwrap();
        let expected_len = output.len();
        output.clear();
        let before = CountingSystem::counts();
        write(&value, Layout::Indented, &mut output).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(output.len(), expected_len);
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn write_reports_an_output_that_refuses_the_text() {
        let failure = write(&Json::Null, Layout::Compact, &mut Broken).unwrap_err();
        assert!(matches!(failure, WriteError::Output(_)), "{failure:?}");
    }
}
