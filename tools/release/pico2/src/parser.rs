//! Parses JSON bytes as Python's `json.loads` parses them.
//!
//! The bytes are decoded first, as UTF-8 with an optional byte order mark,
//! admitting encoded surrogates as Python's `surrogatepass` does; text that
//! Python would decode as UTF-16 or UTF-32 is rejected. The grammar is that
//! of Python's scanner: `NaN`, `Infinity` and `-Infinity` are numbers, a
//! control character inside a string is an error, a repeated key keeps its
//! first place and takes the later value, and whitespace is space, tab, line
//! feed and carriage return.
//!
//! Properties (TEST-8): totality, and bounded memory (the values are bounded
//! by the length of the input, and nesting by [`MAX_DEPTH`]).

use core::ops::RangeInclusive;
use core::str;
use std::io;

use crate::value::{self, Json, Member, Units};

/// Deepest nesting of arrays and objects accepted.
pub(crate) const MAX_DEPTH: usize = 512;

/// The UTF-8 byte order mark.
const BYTE_ORDER_MARK: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// The byte order mark of big-endian UTF-32.
const UTF32_BE_BYTE_ORDER_MARK: [u8; 4] = [0x00, 0x00, 0xFE, 0xFF];

/// The byte order mark of big-endian UTF-16.
const UTF16_BE_BYTE_ORDER_MARK: [u8; 2] = [0xFE, 0xFF];

/// The byte order mark of little-endian UTF-16, which starts the one of
/// little-endian UTF-32.
const UTF16_LE_BYTE_ORDER_MARK: [u8; 2] = [0xFF, 0xFE];

/// Bytes of a surrogate encoded as UTF-8.
const SURROGATE_BYTES: usize = 3;

/// The lead byte of an encoded surrogate.
const SURROGATE_LEAD: u8 = 0xED;

/// The second byte of an encoded surrogate.
const SURROGATE_SECOND: RangeInclusive<u8> = 0xA0..=0xBF;

/// A UTF-8 continuation byte.
const CONTINUATION: RangeInclusive<u8> = 0x80..=0xBF;

/// Payload bits of a UTF-8 continuation byte.
const CONTINUATION_BITS: u32 = 6;

/// Mask of the payload of a UTF-8 continuation byte.
const CONTINUATION_MASK: u8 = 0x3F;

/// Mask of the payload of a three-byte UTF-8 lead byte.
const LEAD_THREE_MASK: u8 = 0x0F;

/// Shift of the payload of a three-byte UTF-8 lead byte: past the payloads
/// of its two continuation bytes.
const LEAD_THREE_SHIFT: u32 = CONTINUATION_BITS * 2;

/// Hex digits of a `\u` escape.
const ESCAPE_DIGITS: usize = 4;

/// Radix of a `\u` escape.
const HEX_RADIX: u32 = 16;

/// Bits of one hex digit.
const HEX_DIGIT_BITS: u32 = 4;

/// Reasons bytes are not a JSON value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParseError {
    /// An integer lies outside the range of `i128`.
    IntegerTooLarge,
    /// The bytes are not UTF-8.
    InvalidEncoding,
    /// The text is not JSON.
    Malformed,
    /// Arrays and objects nest deeper than [`MAX_DEPTH`].
    NestingTooDeep,
    /// The bytes begin as Python would decode them as UTF-16 or UTF-32.
    UnsupportedEncoding,
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: ParseError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        ParseError::IntegerTooLarge => {
            diagnostics.write_all(b"integer lies outside the range of 128 bits")
        }
        ParseError::InvalidEncoding => diagnostics.write_all(b"text is not UTF-8"),
        ParseError::Malformed => diagnostics.write_all(b"text is not JSON"),
        ParseError::NestingTooDeep => diagnostics.write_all(b"arrays and objects nest too deep"),
        ParseError::UnsupportedEncoding => diagnostics.write_all(b"text is UTF-16 or UTF-32"),
    }
}

/// The text being parsed and its reused number lexeme buffer.
struct Parser<'text> {
    /// Reusable ASCII buffer for number lexemes.
    lexeme: Vec<u8>,
    /// The code units not yet consumed.
    rest: &'text [u16],
}

impl Parser<'_> {
    /// Returns the next code unit as a character, without consuming it. A
    /// surrogate becomes the replacement character, which no rule accepts
    /// outside a string.
    fn peek(&self) -> Option<char> {
        let (&unit, _) = self.rest.split_first()?;
        Some(char::from_u32(u32::from(unit)).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    /// Consumes one code unit.
    const fn advance(&mut self) {
        if let Some((_, tail)) = self.rest.split_first() {
            self.rest = tail;
        }
    }

    /// Consumes `expected` when it is the next character, and returns whether
    /// it was.
    fn take(&mut self, expected: char) -> bool {
        if self.peek() != Some(expected) {
            return false;
        }
        self.advance();
        true
    }

    /// Consumes `word` when the text continues with it, and returns whether
    /// it did.
    fn take_word(&mut self, word: &str) -> bool {
        let Some((head, tail)) = self.rest.split_at_checked(word.len()) else { return false };
        if !value::units_equal(head, word) {
            return false;
        }
        self.rest = tail;
        true
    }

    /// Consumes spaces, tabs, line feeds and carriage returns.
    fn skip_whitespace(&mut self) {
        // Bound: each pass consumes one whitespace code unit from `self.rest`.
        while let Some(' ' | '\t' | '\n' | '\r') = self.peek() {
            self.advance();
        }
    }

    /// Parses one value, with `depth` levels of nesting left.
    fn value(&mut self, depth: usize) -> Result<Json, ParseError> {
        match self.peek() {
            Some('{') => self.object(depth),
            Some('[') => self.array(depth),
            Some('"') => Ok(Json::String(self.string()?)),
            Some('-' | '0'..='9') => self.number(),
            Some(_) | None => self.literal(),
        }
    }

    /// Parses `null`, `true`, `false`, `NaN` or `Infinity`.
    fn literal(&mut self) -> Result<Json, ParseError> {
        if self.take_word("null") {
            return Ok(Json::Null);
        }
        if self.take_word("true") {
            return Ok(Json::Boolean(true));
        }
        if self.take_word("false") {
            return Ok(Json::Boolean(false));
        }
        if self.take_word("NaN") {
            return Ok(Json::Float(f64::NAN));
        }
        if self.take_word("Infinity") {
            return Ok(Json::Float(f64::INFINITY));
        }
        Err(ParseError::Malformed)
    }

    /// Parses an object, with `depth` levels of nesting left.
    fn object(&mut self, depth: usize) -> Result<Json, ParseError> {
        let inner = depth.checked_sub(1).ok_or(ParseError::NestingTooDeep)?;
        self.advance();
        let mut members: Vec<Member> = Vec::new();
        self.skip_whitespace();
        if self.take('}') {
            return Ok(Json::Object(members));
        }
        // Bound: every pass consumes one member, and the text is finite.
        loop {
            if self.peek() != Some('"') {
                return Err(ParseError::Malformed);
            }
            let key = self.string()?;
            self.skip_whitespace();
            if !self.take(':') {
                return Err(ParseError::Malformed);
            }
            self.skip_whitespace();
            let value = self.value(inner)?;
            define(&mut members, key, value);
            self.skip_whitespace();
            if self.take('}') {
                return Ok(Json::Object(members));
            }
            if !self.take(',') {
                return Err(ParseError::Malformed);
            }
            self.skip_whitespace();
        }
    }

    /// Parses an array, with `depth` levels of nesting left.
    fn array(&mut self, depth: usize) -> Result<Json, ParseError> {
        let inner = depth.checked_sub(1).ok_or(ParseError::NestingTooDeep)?;
        self.advance();
        let mut items: Vec<Json> = Vec::new();
        self.skip_whitespace();
        if self.take(']') {
            return Ok(Json::Array(items));
        }
        // Bound: every pass consumes one item, and the text is finite.
        loop {
            items.push(self.value(inner)?);
            self.skip_whitespace();
            if self.take(']') {
                return Ok(Json::Array(items));
            }
            if !self.take(',') {
                return Err(ParseError::Malformed);
            }
            self.skip_whitespace();
        }
    }

    /// Parses a string, whose opening quote is the next character.
    fn string(&mut self) -> Result<Units, ParseError> {
        self.advance();
        let mut units = Vec::new();
        // Bound: every pass consumes at least one code unit, and the text is finite.
        loop {
            let (&unit, tail) = self.rest.split_first().ok_or(ParseError::Malformed)?;
            self.rest = tail;
            match char::from_u32(u32::from(unit)) {
                Some('"') => return Ok(units),
                Some('\\') => units.push(self.escape()?),
                Some('\0'..='\u{1F}') => return Err(ParseError::Malformed),
                Some(_) | None => units.push(unit),
            }
        }
    }

    /// Parses the escape after a backslash and returns its code unit.
    fn escape(&mut self) -> Result<u16, ParseError> {
        let letter = self.peek().ok_or(ParseError::Malformed)?;
        self.advance();
        let byte = match letter {
            '"' => b'"',
            '\\' => b'\\',
            '/' => b'/',
            'b' => b'\x08',
            'f' => b'\x0C',
            'n' => b'\n',
            'r' => b'\r',
            't' => b'\t',
            'u' => return self.hex_unit(),
            _ => return Err(ParseError::Malformed),
        };
        Ok(u16::from(byte))
    }

    /// Parses the four hex digits of a `\u` escape.
    fn hex_unit(&mut self) -> Result<u16, ParseError> {
        let mut unit: u32 = 0;
        for _ in 0..ESCAPE_DIGITS {
            let digit = self
                .peek()
                .and_then(|letter| letter.to_digit(HEX_RADIX))
                .ok_or(ParseError::Malformed)?;
            self.advance();
            unit = unit.wrapping_shl(HEX_DIGIT_BITS) | digit;
        }
        u16::try_from(unit).ok().ok_or(ParseError::Malformed)
    }

    /// Parses a number: an integer when it has neither a fraction nor an
    /// exponent, a float otherwise, and `-Infinity`.
    fn number(&mut self) -> Result<Json, ParseError> {
        if self.take_word("-Infinity") {
            return Ok(Json::Float(f64::NEG_INFINITY));
        }
        self.lexeme.clear();
        if self.take('-') {
            self.lexeme.push(b'-');
        }
        match self.peek() {
            Some('0') => self.push_char(),
            Some('1'..='9') => self.push_digits(),
            Some(_) | None => return Err(ParseError::Malformed),
        }
        let has_fraction = self.peek() == Some('.') && self.digit_after(&[]);
        if has_fraction {
            self.push_char();
            self.push_digits();
        }
        let has_exponent = matches!(self.peek(), Some('e' | 'E')) && self.digit_after(&['+', '-']);
        if has_exponent {
            self.push_char();
            if matches!(self.peek(), Some('+' | '-')) {
                self.push_char();
            }
            self.push_digits();
        }
        let Ok(text) = str::from_utf8(&self.lexeme) else { return Err(ParseError::Malformed) };
        if has_fraction || has_exponent {
            let Ok(float) = text.parse::<f64>() else { return Err(ParseError::Malformed) };
            return Ok(Json::Float(float));
        }
        let Ok(integer) = text.parse::<i128>() else { return Err(ParseError::IntegerTooLarge) };
        Ok(Json::Integer(integer))
    }

    /// Returns whether the next character is followed by a digit, with one
    /// of `optional` admitted between them.
    fn digit_after(&self, optional: &[char]) -> bool {
        let Some((_, mut probe)) = self.rest.split_first() else { return false };
        if let Some((&unit, tail)) = probe.split_first()
            && char::from_u32(u32::from(unit)).is_some_and(|letter| optional.contains(&letter))
        {
            probe = tail;
        }
        probe
            .first()
            .and_then(|&unit| char::from_u32(u32::from(unit)))
            .is_some_and(|letter| letter.is_ascii_digit())
    }

    /// Moves the next character, which is ASCII, to `self.lexeme`.
    fn push_char(&mut self) {
        if let Some(letter) = self.peek()
            && let Ok(byte) = u8::try_from(letter)
        {
            self.lexeme.push(byte);
        }
        self.advance();
    }

    /// Moves the ASCII digits that follow to `self.lexeme`.
    fn push_digits(&mut self) {
        // Bound: each pass consumes one ASCII digit from `self.rest`.
        while self.peek().is_some_and(|letter| letter.is_ascii_digit()) {
            self.push_char();
        }
    }
}

/// Parses `bytes` as one JSON value surrounded by optional whitespace.
///
/// Properties: totality, for every input the function returns `Ok` or
/// `Err`; bounded memory, the value holds at most one item per byte of
/// `bytes` and nests at most `MAX_DEPTH` deep; round trip, a value the writer
/// writes parses to a value the writer writes the same. No canonical form:
/// whitespace and escapes have many spellings. No fuzz target exists: the workspace has not set up `cargo fuzz`.
pub(crate) fn parse(bytes: &[u8]) -> Result<Json, ParseError> {
    let units = decode(bytes)?;
    let mut parser = Parser { lexeme: Vec::new(), rest: &units };
    parser.skip_whitespace();
    let value = parser.value(MAX_DEPTH)?;
    parser.skip_whitespace();
    if !parser.rest.is_empty() {
        return Err(ParseError::Malformed);
    }
    Ok(value)
}

/// Adds a member to `members`, or replaces the value of the member that has
/// its key, as a Python `dict` does.
fn define(members: &mut Vec<Member>, key: Units, value: Json) {
    if let Some(member) = members.iter_mut().find(|member| member.key == key) {
        member.value = value;
        return;
    }
    members.push(Member { key, value });
}

/// Decodes `bytes` to UTF-16 code units.
fn decode(bytes: &[u8]) -> Result<Units, ParseError> {
    if starts_wide(bytes) {
        return Err(ParseError::UnsupportedEncoding);
    }
    let mut rest = bytes.strip_prefix(&BYTE_ORDER_MARK).unwrap_or(bytes);
    let mut units = Vec::with_capacity(rest.len());
    // Bound: every pass consumes one encoded surrogate, or the rest of the bytes.
    loop {
        let failure = match str::from_utf8(rest) {
            Ok(text) => {
                units.extend(text.encode_utf16());
                return Ok(units);
            }
            Err(failure) => failure,
        };
        let (valid, invalid) =
            rest.split_at_checked(failure.valid_up_to()).ok_or(ParseError::InvalidEncoding)?;
        let Ok(text) = str::from_utf8(valid) else { return Err(ParseError::InvalidEncoding) };
        units.extend(text.encode_utf16());
        let (unit, tail) = surrogate(invalid).ok_or(ParseError::InvalidEncoding)?;
        units.push(unit);
        rest = tail;
    }
}

/// Returns whether Python's `json.detect_encoding` chooses UTF-16 or UTF-32
/// for `bytes`.
fn starts_wide(bytes: &[u8]) -> bool {
    let marked = bytes.starts_with(&UTF32_BE_BYTE_ORDER_MARK)
        || bytes.starts_with(&UTF16_BE_BYTE_ORDER_MARK)
        || bytes.starts_with(&UTF16_LE_BYTE_ORDER_MARK);
    if marked {
        return true;
    }
    if bytes.starts_with(&BYTE_ORDER_MARK) {
        return false;
    }
    match bytes {
        [first, second, _, _, ..] | [first, second] => *first == 0 || *second == 0,
        [] | [_] | [_, _, _] => false,
    }
}

/// Decodes the surrogate encoded in the three bytes at the front of `bytes`,
/// as Python's `surrogatepass` admits it, and returns it with the bytes
/// after it.
fn surrogate(bytes: &[u8]) -> Option<(u16, &[u8])> {
    let ([lead, second, third], tail) = bytes.split_first_chunk::<SURROGATE_BYTES>()?;
    let encoded = *lead == SURROGATE_LEAD
        && SURROGATE_SECOND.contains(second)
        && CONTINUATION.contains(third);
    if !encoded {
        return None;
    }
    let unit = u16::from(lead & LEAD_THREE_MASK).wrapping_shl(LEAD_THREE_SHIFT)
        | u16::from(second & CONTINUATION_MASK).wrapping_shl(CONTINUATION_BITS)
        | u16::from(third & CONTINUATION_MASK);
    Some((unit, tail))
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;
    use crate::tests::{self, Generator};
    use crate::writer::{self, Layout};

    /// Pieces of JSON text and of text that is not JSON, joined by the
    /// generated tests.
    const PIECES: [&[u8]; 24] = [
        b"{",
        b"}",
        b"[",
        b"]",
        b",",
        b":",
        b" ",
        b"\"a\"",
        b"\"\\u00e9\"",
        b"\"\\ud800\"",
        b"\"",
        b"\\",
        b"1",
        b"-0",
        b"1.5e3",
        b"-",
        b"e",
        b"true",
        b"null",
        b"NaN",
        b"Infinity",
        b"\xff",
        b"\xed\xa0\x80",
        b"99999999999999999999999999999999999999999",
    ];

    /// Parses `bytes` from the system heap.
    fn parsed(bytes: &[u8]) -> Result<Json, ParseError> {
        parse(bytes)
    }

    /// Returns `depth` nested empty arrays.
    fn nested(depth: usize) -> Vec<u8> {
        let mut text = Vec::from("[".repeat(depth));
        text.extend("]".repeat(depth).bytes());
        text
    }

    #[test]
    fn parse_reads_an_integer_without_a_fraction_or_an_exponent() {
        assert!(matches!(parsed(b"-0"), Ok(Json::Integer(0))));
        assert!(matches!(parsed(b" 42 \n"), Ok(Json::Integer(42))));
    }

    #[test]
    fn parse_reads_a_float_with_a_fraction_or_an_exponent() {
        assert!(
            matches!(parsed(b"1.0"), Ok(Json::Float(number)) if number.total_cmp(&1.0_f64).is_eq())
        );
        assert!(
            matches!(parsed(b"1e2"), Ok(Json::Float(number)) if number.total_cmp(&100.0_f64).is_eq())
        );
    }

    #[test]
    fn parse_reads_the_constants_python_writes() {
        assert!(matches!(parsed(b"-Infinity"), Ok(Json::Float(f64::NEG_INFINITY))));
        assert!(matches!(parsed(b"NaN"), Ok(Json::Float(number)) if number.is_nan()));
    }

    #[test]
    fn parse_reads_the_literal_names() {
        assert!(matches!(parsed(b"true"), Ok(Json::Boolean(true))));
        assert!(matches!(parsed(b"null"), Ok(Json::Null)));
    }

    #[test]
    fn parse_keeps_the_first_place_and_the_last_value_of_a_repeated_key() {
        let value = parsed(br#"{"a": 1, "b": 2, "a": 3}"#).unwrap();
        let Json::Object(members) = &value else { panic!("not an object: {value:?}") };
        let keys: Vec<String> =
            members.iter().map(|member| String::from_utf16(&member.key).unwrap()).collect();
        assert_eq!(keys, ["a", "b"]);
        assert_eq!(value.member("a").and_then(Json::integer), Some(3));
    }

    #[test]
    fn parse_decodes_escapes_and_admits_encoded_surrogates() {
        let value = parsed(b"\"\\u00e9\\ud83d\\ude00\\n\xed\xa0\x80\xc3\xa9\"").unwrap();
        assert_eq!(value.units(), Some(&[0xE9, 0xD83D, 0xDE00, 0x0A, 0xD800, 0xE9][..]));
    }

    #[test]
    fn parse_drops_the_utf8_byte_order_mark() {
        assert!(matches!(parsed(b"\xef\xbb\xbf7"), Ok(Json::Integer(7))));
    }

    #[test]
    fn parse_rejects_text_that_is_not_json() {
        let cases: [&[u8]; 12] = [
            b"",
            b"01",
            b"1.",
            b"1e",
            b"-",
            b"[1,]",
            b"{\"a\" 1}",
            b"{1: 2}",
            b"\"\x01\"",
            b"\"\\x\"",
            b"nul",
            b"[1] x",
        ];
        for text in cases {
            assert_eq!(parsed(text).unwrap_err(), ParseError::Malformed, "{text:?}");
        }
    }

    #[test]
    fn parse_rejects_bytes_that_are_not_utf8() {
        for text in [&b"\"\xff\""[..], b"\"\xed\xa0\"", b"\"\xc0\x80\""] {
            assert_eq!(parsed(text).unwrap_err(), ParseError::InvalidEncoding, "{text:?}");
        }
    }

    #[test]
    fn parse_rejects_text_python_reads_as_utf16_or_utf32() {
        for text in
            [&b"\x00\x00\xfe\xff"[..], b"\xff\xfe1\x00", b"\xfe\xff\x001", b"1\x00", b"\x001\x002"]
        {
            assert_eq!(parsed(text).unwrap_err(), ParseError::UnsupportedEncoding, "{text:?}");
        }
    }

    #[test]
    fn parse_accepts_the_largest_and_the_least_integer() {
        assert!(matches!(
            parsed(b"170141183460469231731687303715884105727"),
            Ok(Json::Integer(i128::MAX))
        ));
        assert!(matches!(
            parsed(b"-170141183460469231731687303715884105728"),
            Ok(Json::Integer(i128::MIN))
        ));
    }

    #[test]
    fn parse_rejects_an_integer_past_the_largest() {
        let text = "170141183460469231731687303715884105728";
        assert_eq!(parsed(text.as_bytes()).unwrap_err(), ParseError::IntegerTooLarge);
    }

    #[test]
    fn parse_accepts_the_deepest_nesting() {
        assert!(matches!(parsed(&nested(MAX_DEPTH)), Ok(Json::Array(_))));
    }

    #[test]
    fn parse_rejects_nesting_past_the_deepest() {
        assert_eq!(parsed(&nested(MAX_DEPTH + 1)).unwrap_err(), ParseError::NestingTooDeep);
    }

    /// Writes `value` compactly.
    fn compact(value: &Json) -> Vec<u8> {
        let mut output = Vec::new();
        writer::write(value, Layout::Compact, &mut output).unwrap();
        output
    }

    #[test]
    fn parsing_numbers_reuses_the_warmed_lexeme_buffer() {
        let first: Vec<u16> = "1234567890.125e-4".encode_utf16().collect();
        let next: Vec<u16> = "-987654321.5e+2".encode_utf16().collect();
        let mut parser = Parser { lexeme: Vec::new(), rest: &first };
        assert!(matches!(parser.number(), Ok(Json::Float(_))));
        parser.rest = &next;
        let before = CountingSystem::counts();
        let value = parser.number();
        let after = CountingSystem::counts();
        assert!(matches!(value, Ok(Json::Float(_))));
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn parse_returns_for_every_generated_input_and_round_trips_what_it_accepts() {
        let mut generator = Generator::new(0x5049_434F_324A_534E);
        for _ in 0..tests::DRAWS {
            let text = generator.joined(&PIECES, 24);
            let Ok(value) = parsed(&text) else { continue };
            let written = compact(&value);
            assert_eq!(compact(&parsed(&written).unwrap()), written, "{text:?}");
        }
    }
}
