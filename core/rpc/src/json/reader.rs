//! A pull reader of JSON text, and the decoding of the strings and integers it returns.
//!
//! The reader validates the grammar and the nesting as it goes and returns each token with the raw
//! bytes it covers; strings stay escaped until [`DecodedString`] decodes them.

use core::error::Error;
use core::{fmt, str};

use crate::json::hex;

/// Deepest nesting of arrays and objects the reader admits.
pub const MAX_JSON_DEPTH: usize = 8;

/// The JSON literal `true`.
pub const TRUE: &[u8] = b"true";

/// The JSON literal `false`.
pub const FALSE: &[u8] = b"false";

/// The JSON literal `null`.
pub const NULL: &[u8] = b"null";

/// Bytes of the hex digits of a `\u` escape.
const ESCAPE_DIGITS: usize = 4;

/// Bytes from a high surrogate's last digit to the end of a following low surrogate escape.
const LOW_SURROGATE_ESCAPE: usize = 6;

/// First high surrogate.
const HIGH_SURROGATE_FIRST: u16 = 0xD800;

/// Last high surrogate.
const HIGH_SURROGATE_LAST: u16 = 0xDBFF;

/// First low surrogate.
const LOW_SURROGATE_FIRST: u16 = 0xDC00;

/// Last low surrogate.
const LOW_SURROGATE_LAST: u16 = 0xDFFF;

/// First scalar a surrogate pair encodes.
const SUPPLEMENTARY_FIRST: u32 = 0x1_0000;

/// Bits of a surrogate's payload.
const SURROGATE_BITS: u32 = 10;

/// Bits of one hex digit.
const NIBBLE_BITS: u32 = 4;

/// Base of decimal digits.
const DECIMAL_BASE: u64 = 10;

/// Magnitude of `i64::MIN`, which `i64` itself cannot hold.
const I64_MIN_MAGNITUDE: u64 = 1 << 63;

/// The byte a `\\b` escape stands for.
const BACKSPACE: u8 = 0x08;

/// The byte a `\\f` escape stands for.
const FORM_FEED: u8 = 0x0C;

/// Bytes of one machine word for SWAR scanning.
const WORD_BYTES: usize = size_of::<usize>();

/// Low bit of every byte lane in a machine word.
const SWAR_LO: usize = usize::from_le_bytes([0x01; WORD_BYTES]);

/// High bit of every byte lane in a machine word.
const SWAR_HI: usize = usize::from_le_bytes([0x80; WORD_BYTES]);

/// Space byte repeated across every lane of a machine word.
const SWAR_SPACE: usize = usize::from_le_bytes([b' '; WORD_BYTES]);

/// Double-quote byte repeated across every lane of a machine word.
const SWAR_QUOTE: usize = usize::from_le_bytes([b'"'; WORD_BYTES]);

/// Backslash byte repeated across every lane of a machine word.
const SWAR_SLASH: usize = usize::from_le_bytes([b'\\'; WORD_BYTES]);

/// Bytes of the UTF-8 encoding of any scalar.
const MAX_UTF8_BYTES: usize = 4;

/// Reasons the reader rejects JSON text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The text is not JSON.
    Malformed,
    /// Arrays and objects nest deeper than [`MAX_JSON_DEPTH`].
    NestingTooDeep,
}

impl fmt::Display for ParseError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "JSON text is malformed",
            Self::NestingTooDeep => "JSON nesting exceeds maximum depth",
        })
    }
}

impl Error for ParseError {}

/// Reasons the escaped bytes of a string do not decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnescapeError {
    /// An escape is not a JSON escape, or a surrogate is unpaired.
    Malformed,
}

impl fmt::Display for UnescapeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "JSON string escape sequence is malformed",
        })
    }
}

impl Error for UnescapeError {}

/// One token of JSON text; slices borrow the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'input> {
    /// `{`.
    BeginObject,
    /// `}`.
    EndObject,
    /// `[`.
    BeginArray,
    /// `]`.
    EndArray,
    /// An object key, still escaped, without its quotes.
    Key(&'input [u8]),
    /// A string value, still escaped, without its quotes.
    String(&'input [u8]),
    /// A number, as written.
    Number(&'input [u8]),
    /// `true` or `false`.
    Boolean(bool),
    /// `null`.
    Null,
}

/// What an open array or object admits next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NextToken {
    /// A key or the end of an object just opened.
    ObjectKeyOrEnd,
    /// A key, after a comma.
    ObjectKey,
    /// The colon after a key.
    ObjectColon,
    /// The value after a colon.
    ObjectValue,
    /// A comma or the end of an object, after a value.
    ObjectCommaOrEnd,
    /// A value or the end of an array just opened.
    ArrayValueOrEnd,
    /// A value, after a comma.
    ArrayValue,
    /// A comma or the end of an array, after a value.
    ArrayCommaOrEnd,
}

/// A pull reader over borrowed JSON text.
#[derive(Debug, Clone)]
pub struct Reader<'input> {
    /// The text.
    input: &'input [u8],
    /// Offset of the next byte to read.
    index: usize,
    /// Offset of the last value token, which is never an object key or a closing delimiter.
    value_start: usize,
    /// What each open array or object admits next, outermost first.
    frames: [NextToken; MAX_JSON_DEPTH],
    /// Number of open arrays and objects.
    depth: usize,
    /// Whether the root value has begun.
    root_started: bool,
}

impl<'input> Reader<'input> {
    /// A reader at the start of `input`.
    #[must_use]
    pub const fn new(input: &'input [u8]) -> Self {
        Self {
            input,
            index: 0,
            value_start: 0,
            frames: [NextToken::ObjectKeyOrEnd; MAX_JSON_DEPTH],
            depth: 0,
            root_started: false,
        }
    }

    /// Offset of the last value token read.
    #[must_use]
    pub const fn value_start(&self) -> usize {
        self.value_start
    }

    /// Number of open arrays and objects.
    #[must_use]
    pub const fn depth(&self) -> usize {
        self.depth
    }

    // laws: unverified -- slices borrowed JSON input with dynamic start index
    /// The text from `start` to the next byte to read.
    #[must_use]
    pub fn span(&self, start: usize) -> &'input [u8] {
        self.input.get(start..self.index).unwrap_or(&[])
    }

    // laws: unverified -- loops over arbitrary JSON token stream
    /// Returns the next token, or `None` after the root value and its trailing whitespace.
    pub fn read(&mut self) -> Result<Option<Token<'input>>, ParseError> {
        // Bound: every pass returns, or consumes a colon or a comma of the input.
        loop {
            self.skip_whitespace();
            let Some(top) = self.depth.checked_sub(1) else {
                if !self.root_started {
                    let token = self.value()?;
                    self.root_started = true;
                    return Ok(Some(token));
                }
                if self.index == self.input.len() {
                    return Ok(None);
                }
                return Err(ParseError::Malformed);
            };
            let Some(&frame) = self.frames.get(top) else { return Err(ParseError::Malformed) };
            match frame {
                NextToken::ObjectKeyOrEnd => {
                    if self.accept(b'}') {
                        self.depth = top;
                        return Ok(Some(Token::EndObject));
                    }
                    return self.key(top).map(Some);
                }
                NextToken::ObjectKey => return self.key(top).map(Some),
                NextToken::ObjectColon => {
                    if !self.accept(b':') {
                        return Err(ParseError::Malformed);
                    }
                    self.admit_next(top, NextToken::ObjectValue);
                }
                NextToken::ObjectValue => {
                    let token = self.value()?;
                    self.admit_next(top, NextToken::ObjectCommaOrEnd);
                    return Ok(Some(token));
                }
                NextToken::ObjectCommaOrEnd => {
                    if self.accept(b'}') {
                        self.depth = top;
                        return Ok(Some(Token::EndObject));
                    }
                    if !self.accept(b',') {
                        return Err(ParseError::Malformed);
                    }
                    self.admit_next(top, NextToken::ObjectKey);
                }
                NextToken::ArrayValueOrEnd => {
                    if self.accept(b']') {
                        self.depth = top;
                        return Ok(Some(Token::EndArray));
                    }
                    return self.array_value(top).map(Some);
                }
                NextToken::ArrayValue => return self.array_value(top).map(Some),
                NextToken::ArrayCommaOrEnd => {
                    if self.accept(b']') {
                        self.depth = top;
                        return Ok(Some(Token::EndArray));
                    }
                    if !self.accept(b',') {
                        return Err(ParseError::Malformed);
                    }
                    self.admit_next(top, NextToken::ArrayValue);
                }
            }
        }
    }

    // laws: unverified -- delegates to Reader::read over arbitrary JSON
    /// Returns the next token, which must exist.
    pub fn read_required(&mut self) -> Result<Token<'input>, ParseError> {
        self.read()?.ok_or(ParseError::Malformed)
    }

    // laws: unverified -- loops over nested JSON values via Reader::read_required
    /// Reads past the value that begins with `first`, the token just read.
    pub fn skip_value(&mut self, first: &Token<'input>) -> Result<(), ParseError> {
        if matches!(*first, Token::BeginObject | Token::BeginArray) {
            let depth = self.depth;
            // Bound: every pass reads one token, consuming input, until the value closes.
            while self.depth >= depth {
                let _: Token<'_> = self.read_required()?;
            }
        }
        Ok(())
    }

    /// Reads an object key into the frame at `top`.
    fn key(&mut self, top: usize) -> Result<Token<'input>, ParseError> {
        if !self.peek(b'"') {
            return Err(ParseError::Malformed);
        }
        let raw = self.escaped_string()?;
        self.admit_next(top, NextToken::ObjectColon);
        Ok(Token::Key(raw))
    }

    /// Reads an array element into the frame at `top`.
    fn array_value(&mut self, top: usize) -> Result<Token<'input>, ParseError> {
        let token = self.value()?;
        self.admit_next(top, NextToken::ArrayCommaOrEnd);
        Ok(token)
    }

    /// Records what the frame at `top` admits next.
    fn admit_next(&mut self, top: usize, next: NextToken) {
        if let Some(frame) = self.frames.get_mut(top) {
            *frame = next;
        }
    }

    /// Reads one value token.
    fn value(&mut self) -> Result<Token<'input>, ParseError> {
        self.value_start = self.index;
        let Some(&first) = self.input.get(self.index) else { return Err(ParseError::Malformed) };
        match first {
            b'{' => {
                self.advance(1);
                self.push(NextToken::ObjectKeyOrEnd)?;
                Ok(Token::BeginObject)
            }
            b'[' => {
                self.advance(1);
                self.push(NextToken::ArrayValueOrEnd)?;
                Ok(Token::BeginArray)
            }
            b'"' => Ok(Token::String(self.escaped_string()?)),
            b't' => {
                self.literal(TRUE)?;
                Ok(Token::Boolean(true))
            }
            b'f' => {
                self.literal(FALSE)?;
                Ok(Token::Boolean(false))
            }
            b'n' => {
                self.literal(NULL)?;
                Ok(Token::Null)
            }
            b'-' | b'0'..=b'9' => Ok(Token::Number(self.number()?)),
            _ => Err(ParseError::Malformed),
        }
    }

    /// Opens an array or object whose next token is `next`.
    fn push(&mut self, next: NextToken) -> Result<(), ParseError> {
        let Some(frame) = self.frames.get_mut(self.depth) else {
            return Err(ParseError::NestingTooDeep);
        };
        *frame = next;
        self.depth = self.depth.saturating_add(1);
        Ok(())
    }

    /// Reads a quoted string and returns its escaped bytes.
    fn escaped_string(&mut self) -> Result<&'input [u8], ParseError> {
        if !self.accept(b'"') {
            return Err(ParseError::Malformed);
        }
        let start = self.index;
        // Bound: every iteration advances `self.index` by at least one byte or returns.
        while let Some(&byte) = self.input.get(self.index) {
            match byte {
                b'"' => {
                    let raw = self.span(start);
                    self.advance(1);
                    return Ok(raw);
                }
                b'\\' => {
                    self.advance(1);
                    let Some(&escaped) = self.input.get(self.index) else {
                        return Err(ParseError::Malformed);
                    };
                    match escaped {
                        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => self.advance(1),
                        b'u' => {
                            let _: u32 = escaped_codepoint(self.input, &mut self.index)
                                .map_err(UnescapeError::into_parse)?;
                        }
                        _ => return Err(ParseError::Malformed),
                    }
                }
                _ if byte < b' ' => return Err(ParseError::Malformed),
                _ if byte.is_ascii() => {
                    self.advance(1);
                    self.skip_plain_ascii();
                }
                _ => {
                    let length = utf8_sequence_len(byte).ok_or(ParseError::Malformed)?;
                    let end = self.index.saturating_add(length);
                    let sequence = self.input.get(self.index..end).ok_or(ParseError::Malformed)?;
                    if str::from_utf8(sequence).is_err() {
                        return Err(ParseError::Malformed);
                    }
                    self.index = end;
                }
            }
        }
        Err(ParseError::Malformed)
    }

    /// Reads a number and returns its bytes.
    fn number(&mut self) -> Result<&'input [u8], ParseError> {
        let start = self.index;
        let _: bool = self.accept(b'-');
        if self.index == self.input.len() {
            return Err(ParseError::Malformed);
        }
        if self.accept(b'0') {
            if self.peek_digit() {
                return Err(ParseError::Malformed);
            }
        } else {
            if !self.peek_digit() {
                return Err(ParseError::Malformed);
            }
            self.skip_digits();
        }
        if self.accept(b'.') {
            if !self.peek_digit() {
                return Err(ParseError::Malformed);
            }
            self.skip_digits();
        }
        if self.peek(b'e') || self.peek(b'E') {
            self.advance(1);
            if self.peek(b'+') || self.peek(b'-') {
                self.advance(1);
            }
            if !self.peek_digit() {
                return Err(ParseError::Malformed);
            }
            self.skip_digits();
        }
        Ok(self.span(start))
    }

    /// Reads the literal `expected`.
    fn literal(&mut self, expected: &[u8]) -> Result<(), ParseError> {
        let rest = self.input.get(self.index..).unwrap_or(&[]);
        if !rest.starts_with(expected) {
            return Err(ParseError::Malformed);
        }
        self.advance(expected.len());
        Ok(())
    }

    /// Reads past JSON whitespace.
    fn skip_whitespace(&mut self) {
        // Bound: every pass advances `self.index` by one byte until non-whitespace or end.
        while let Some(b' ' | b'\t' | b'\r' | b'\n') = self.input.get(self.index) {
            self.advance(1);
        }
    }

    /// Reads past unescaped printable ASCII bytes in word-sized chunks.
    fn skip_plain_ascii(&mut self) {
        // Bound: every pass advances `self.index` by `WORD_BYTES` or exits on a special byte.
        while let Some(chunk) =
            self.input.get(self.index..).and_then(<[u8]>::first_chunk::<WORD_BYTES>)
        {
            let mask = special_json_bytes_mask(usize::from_le_bytes(*chunk));
            if mask == 0 {
                self.advance(WORD_BYTES);
                continue;
            }
            let plain = usize::try_from(mask.trailing_zeros() / u8::BITS).unwrap_or(0);
            self.advance(plain);
            break;
        }
    }

    /// Reads past decimal digits.
    fn skip_digits(&mut self) {
        // Bound: every pass advances `self.index` by one byte until a non-digit or end.
        while self.peek_digit() {
            self.advance(1);
        }
    }

    /// Whether the next byte is a decimal digit.
    fn peek_digit(&self) -> bool {
        self.input.get(self.index).is_some_and(u8::is_ascii_digit)
    }

    /// Whether the next byte is `byte`.
    fn peek(&self, byte: u8) -> bool {
        self.input.get(self.index) == Some(&byte)
    }

    /// Reads the next byte when it is `byte`, and returns whether it was.
    fn accept(&mut self, byte: u8) -> bool {
        if !self.peek(byte) {
            return false;
        }
        self.advance(1);
        true
    }

    /// Moves past `count` bytes that the caller has seen in the input.
    const fn advance(&mut self, count: usize) {
        self.index = self.index.saturating_add(count);
    }
}

impl<'input> Token<'input> {
    /// The key of an object member, or `None` at the end of the object.
    pub const fn key_or_end(&self) -> Result<Option<&'input [u8]>, ParseError> {
        match *self {
            Token::EndObject => Ok(None),
            Token::Key(key) => Ok(Some(key)),
            Token::BeginObject
            | Token::BeginArray
            | Token::EndArray
            | Token::String(_)
            | Token::Number(_)
            | Token::Boolean(_)
            | Token::Null => Err(ParseError::Malformed),
        }
    }
}

impl UnescapeError {
    /// The reader's error for a string that does not decode.
    #[must_use]
    pub const fn into_parse(self) -> ParseError {
        match self {
            Self::Malformed => ParseError::Malformed,
        }
    }
}

/// The decoded UTF-8 bytes of a raw key or string token, one at a time.
#[derive(Debug, Clone)]
pub struct DecodedString<'input> {
    /// The escaped bytes.
    raw: &'input [u8],
    /// Offset of the next escaped byte.
    index: usize,
    /// The UTF-8 encoding of the last `\u` escape.
    encoded: [u8; MAX_UTF8_BYTES],
    /// Offset of the next byte of `encoded` to return.
    encoded_index: usize,
    /// Bytes of `encoded` in use.
    encoded_len: usize,
}

impl<'input> DecodedString<'input> {
    /// The decoding of `raw`, from its start.
    #[must_use]
    pub const fn new(raw: &'input [u8]) -> Self {
        Self { raw, index: 0, encoded: [0; MAX_UTF8_BYTES], encoded_index: 0, encoded_len: 0 }
    }

    /// Returns the underlying escaped byte slice.
    #[must_use]
    pub const fn raw(&self) -> &'input [u8] {
        self.raw
    }

    // laws: unverified -- indexes raw escaped slice and decodes UTF-8 escapes
    /// Returns the next decoded byte, or `None` at the end.
    // reason: 1 out-of-line copy keeps the RPC links small; each inlined copy is larger.
    #[inline(never)]
    pub fn next_byte(&mut self) -> Result<Option<u8>, UnescapeError> {
        if self.encoded_index < self.encoded_len {
            let byte = self.encoded.get(self.encoded_index).copied();
            self.encoded_index = self.encoded_index.saturating_add(1);
            return Ok(byte);
        }
        let Some(&byte) = self.raw.get(self.index) else { return Ok(None) };
        if byte != b'\\' {
            self.index = self.index.saturating_add(1);
            return Ok(Some(byte));
        }
        self.escaped_byte().map(Some)
    }

    /// Decodes the escape at the next byte and returns its first decoded byte.
    // reason: keeps escape decoding's frame out of every unescaped byte across 1 call site.
    #[inline(never)]
    fn escaped_byte(&mut self) -> Result<u8, UnescapeError> {
        self.index = self.index.saturating_add(1);
        let Some(&escaped) = self.raw.get(self.index) else { return Err(UnescapeError::Malformed) };
        if escaped == b'u' {
            let scalar = escaped_codepoint(self.raw, &mut self.index)?;
            let decoded = char::from_u32(scalar).ok_or(UnescapeError::Malformed)?;
            self.encoded_len = decoded.encode_utf8(&mut self.encoded).len();
            self.encoded_index = 1;
            let [first, ..] = self.encoded;
            return Ok(first);
        }
        let byte = match escaped {
            b'"' | b'\\' | b'/' => escaped,
            b'b' => BACKSPACE,
            b'f' => FORM_FEED,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            _ => return Err(UnescapeError::Malformed),
        };
        self.index = self.index.saturating_add(1);
        Ok(byte)
    }
}

// laws: unverified -- scans slice for backslash and streams JSON unescapes
/// Whether the decoding of the raw string `raw` is `expected`.
// reason: prevents 400+ unrolled `next_byte` loops across `bittensor_rpc::response`, saving 10 KB flash on
// Cortex-M33.
#[inline(never)]
pub fn string_eq(raw: &[u8], expected: &[u8]) -> Result<bool, UnescapeError> {
    if !raw.contains(&b'\\') {
        return Ok(raw == expected);
    }
    let mut decoded = DecodedString::new(raw);
    let mut rest = expected;
    // Bound: every pass decodes one byte from `raw` until exhausted or mismatched.
    while let Some(byte) = decoded.next_byte()? {
        let Some((&first, tail)) = rest.split_first() else { return Ok(false) };
        if first != byte {
            return Ok(false);
        }
        rest = tail;
    }
    Ok(rest.is_empty())
}

/// High-bit mask of every lane in `word` holding a control byte, a non-ASCII byte, `"` or `\`.
///
/// The lowest set bit corresponds to the earliest such byte in little-endian lane order.
const fn special_json_bytes_mask(word: usize) -> usize {
    let non_ascii = word & SWAR_HI;
    let control = word.wrapping_sub(SWAR_SPACE) & !word & SWAR_HI;
    let quote_xor = word ^ SWAR_QUOTE;
    let quote = quote_xor.wrapping_sub(SWAR_LO) & !quote_xor & SWAR_HI;
    let slash_xor = word ^ SWAR_SLASH;
    let slash = slash_xor.wrapping_sub(SWAR_LO) & !slash_xor & SWAR_HI;
    non_ascii | control | quote | slash
}

// laws: unverified -- splits sign and iterates decimal digits of slice
/// The `i64` a JSON number holds, when it is an integer of that range written without a
/// leading zero.
#[must_use]
pub fn parse_i64(raw: &[u8]) -> Option<i64> {
    let (negative, magnitude) = parse_integer(raw)?;
    if !negative {
        return i64::try_from(magnitude).ok();
    }
    if magnitude == I64_MIN_MAGNITUDE {
        return Some(i64::MIN);
    }
    i64::try_from(magnitude).ok().map(i64::wrapping_neg)
}

// laws: unverified -- iterates decimal digits of arbitrary JSON number slice
/// The `u64` a JSON number holds, when it is a non-negative integer of that range written
/// without a leading zero.
#[must_use]
pub fn parse_u64(raw: &[u8]) -> Option<u64> {
    let (negative, magnitude) = parse_integer(raw)?;
    if negative {
        return None;
    }
    Some(magnitude)
}

/// The sign and the magnitude of a decimal integer without a leading zero.
fn parse_integer(raw: &[u8]) -> Option<(bool, u64)> {
    let (negative, digits) = match raw.split_first() {
        Some((b'-', digits)) => (true, digits),
        Some(_) => (false, raw),
        None => return None,
    };
    let (&first, rest) = digits.split_first()?;
    if first == b'0' && !rest.is_empty() {
        return None;
    }
    let mut magnitude: u64 = 0;
    for &digit in digits {
        if !digit.is_ascii_digit() {
            return None;
        }
        magnitude = magnitude
            .checked_mul(DECIMAL_BASE)?
            .checked_add(u64::from(digit.wrapping_sub(b'0')))?;
    }
    Some((negative, magnitude))
}

/// The bytes of the UTF-8 sequence that the non-ASCII byte `first` begins, or `None` when it
/// begins none.
fn utf8_sequence_len(first: u8) -> Option<usize> {
    let length = usize::try_from(first.leading_ones()).ok()?;
    if (2..=MAX_UTF8_BYTES).contains(&length) { Some(length) } else { None }
}

/// Decodes the `\u` escape whose `u` is at `*index` in `raw`, with its low surrogate when it is a
/// high one, and moves `*index` past it.
fn escaped_codepoint(raw: &[u8], index: &mut usize) -> Result<u32, UnescapeError> {
    if raw.get(*index) != Some(&b'u') {
        return Err(UnescapeError::Malformed);
    }
    *index = index.saturating_add(1);
    let first = hex4(raw, *index)?;
    *index = index.saturating_add(ESCAPE_DIGITS);
    if (HIGH_SURROGATE_FIRST..=HIGH_SURROGATE_LAST).contains(&first) {
        let rest = raw.get(*index..).unwrap_or(&[]);
        if rest.len() < LOW_SURROGATE_ESCAPE || !rest.starts_with(b"\\u") {
            return Err(UnescapeError::Malformed);
        }
        *index = index.saturating_add(2);
        let second = hex4(raw, *index)?;
        *index = index.saturating_add(ESCAPE_DIGITS);
        if !(LOW_SURROGATE_FIRST..=LOW_SURROGATE_LAST).contains(&second) {
            return Err(UnescapeError::Malformed);
        }
        let high = u32::from(first.wrapping_sub(HIGH_SURROGATE_FIRST));
        let low = u32::from(second.wrapping_sub(LOW_SURROGATE_FIRST));
        return Ok(SUPPLEMENTARY_FIRST.wrapping_add((high << SURROGATE_BITS) | low));
    }
    if (LOW_SURROGATE_FIRST..=LOW_SURROGATE_LAST).contains(&first) {
        return Err(UnescapeError::Malformed);
    }
    Ok(u32::from(first))
}

/// The value of the four hex digits at `start` in `raw`.
fn hex4(raw: &[u8], start: usize) -> Result<u16, UnescapeError> {
    let digits = raw.get(start..).and_then(<[u8]>::first_chunk::<ESCAPE_DIGITS>);
    let Some(digits) = digits else { return Err(UnescapeError::Malformed) };
    let mut value: u16 = 0;
    for &digit in digits {
        let nibble = hex::digit(digit).ok_or(UnescapeError::Malformed)?;
        value = (value << NIBBLE_BITS) | u16::from(nibble);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads every token of `input`.
    fn skip_all(input: &[u8]) -> Result<(), ParseError> {
        let mut reader = Reader::new(input);
        while reader.read()?.is_some() {}
        Ok(())
    }

    /// Writes `raw` between quotes into `storage` and returns the quoted text.
    fn quoted<'storage>(raw: &[u8], storage: &'storage mut [u8]) -> &'storage [u8] {
        let mut len = 0;
        for &byte in b"\"".iter().chain(raw).chain(b"\"") {
            storage[len] = byte;
            len = len.saturating_add(1);
        }
        &storage[..len]
    }

    #[test]
    fn object_grammar_yields_every_token() {
        let mut reader = Reader::new(br#"{"id":14,"ok":true,"data":null}"#);
        assert_eq!(reader.read_required(), Ok(Token::BeginObject));
        assert_eq!(reader.read_required(), Ok(Token::Key(b"id")));
        assert_eq!(reader.read_required(), Ok(Token::Number(b"14")));
        assert_eq!(reader.read_required(), Ok(Token::Key(b"ok")));
        assert_eq!(reader.read_required(), Ok(Token::Boolean(true)));
        assert_eq!(reader.read_required(), Ok(Token::Key(b"data")));
        assert_eq!(reader.read_required(), Ok(Token::Null));
        assert_eq!(reader.read_required(), Ok(Token::EndObject));
        assert_eq!(reader.read(), Ok(None));
    }

    #[test]
    fn nesting_is_admitted_to_the_ceiling_and_not_past_it() {
        assert_eq!(skip_all(b"[[[[[[[[0]]]]]]]]"), Ok(()));
        assert_eq!(skip_all(b"[[[[[[[[[0]]]]]]]]]"), Err(ParseError::NestingTooDeep));
        assert_eq!(skip_all(br#"{"a":{"a":{"a":{"a":{"a":{"a":{"a":{"a":0}}}}}}}}"#), Ok(()));
        assert_eq!(
            skip_all(br#"{"a":{"a":{"a":{"a":{"a":{"a":{"a":{"a":{"a":0}}}}}}}}}"#),
            Err(ParseError::NestingTooDeep)
        );
    }

    #[test]
    fn strings_are_scanned_at_every_offset_and_length() {
        let mut storage = [0_u8; 40];
        for offset in 0_usize..8 {
            for raw_len in 0_usize..17 {
                let end = offset.saturating_add(raw_len).saturating_add(2);
                let input = &mut storage[offset..end];
                input.fill(b'a');
                input[0] = b'"';
                input[raw_len.saturating_add(1)] = b'"';
                let mut reader = Reader::new(input);
                let Ok(Token::String(raw)) = reader.read_required() else { panic!("no string") };
                assert_eq!(raw.len(), raw_len);
                assert_eq!(reader.read(), Ok(None));
            }
        }
        for control_index in 1..18 {
            let mut input = [b'a'; 20];
            input[0] = b'"';
            input[control_index] = 0x1F;
            input[19] = b'"';
            assert_eq!(skip_all(&input), Err(ParseError::Malformed));
        }
        for lane in 0_usize..8 {
            let mut input = [b'a'; 20];
            input[0] = b'"';
            input[lane.saturating_add(1)] = b'\\';
            input[lane.saturating_add(2)] = b'n';
            input[19] = b'"';
            let mut reader = Reader::new(&input);
            let Ok(Token::String(raw)) = reader.read_required() else { panic!("no string") };
            assert_eq!(raw[lane], b'\\');
            assert_eq!(reader.read(), Ok(None));
        }
    }

    #[test]
    fn decoded_strings_validate_escapes() {
        assert_eq!(
            string_eq(br#"\"\\\/\b\f\n\r\t"#, &[0x22, 0x5C, 0x2F, 0x08, 0x0C, 0x0A, 0x0D, 0x09]),
            Ok(true)
        );
        assert_eq!(string_eq(br"\ud83d\ude80", &[0xF0, 0x9F, 0x9A, 0x80]), Ok(true));
        assert_eq!(string_eq(br"\ud83d", b""), Err(UnescapeError::Malformed));
        assert_eq!(string_eq(br"j\u0073onrpc", b"jsonrpc"), Ok(true));
        assert_eq!(string_eq(br"\u0032.0", b"2.0"), Ok(true));
        assert_eq!(string_eq(b"result", b"error"), Ok(false));
        assert_eq!(string_eq(b"resul", b"result"), Ok(false));
        assert_eq!(string_eq(b"results", b"result"), Ok(false));
    }

    #[test]
    fn parse_i64_checks_both_ends_of_its_range() {
        assert_eq!(parse_i64(b"0"), Some(0));
        assert_eq!(parse_i64(b"-32602"), Some(-32602));
        assert_eq!(parse_i64(b"9223372036854775807"), Some(i64::MAX));
        assert_eq!(parse_i64(b"-9223372036854775808"), Some(i64::MIN));
        assert_eq!(parse_i64(b"9223372036854775808"), None);
        assert_eq!(parse_i64(b"-9223372036854775809"), None);
        assert_eq!(parse_i64(b"01"), None);
        assert_eq!(parse_i64(b""), None);
        assert_eq!(parse_i64(b"-"), None);
    }

    #[test]
    fn parse_u64_accepts_the_full_request_id_domain() {
        assert_eq!(parse_u64(b"0"), Some(0));
        assert_eq!(parse_u64(b"18446744073709551615"), Some(u64::MAX));
        assert_eq!(parse_u64(b"18446744073709551616"), None);
        assert_eq!(parse_u64(b"-0"), None);
    }

    #[test]
    fn numbers_are_read_before_integer_conversion() {
        let mut reader = Reader::new(b"[0,-0,1.25,6.02e23,-2E-3,18446744073709551616]");
        assert_eq!(reader.read_required(), Ok(Token::BeginArray));
        for expected in [&b"0"[..], b"-0", b"1.25", b"6.02e23", b"-2E-3", b"18446744073709551616"] {
            assert_eq!(reader.read_required(), Ok(Token::Number(expected)));
        }
        assert_eq!(reader.read_required(), Ok(Token::EndArray));
        assert_eq!(reader.read(), Ok(None));
        assert_eq!(parse_i64(b"1.25"), None);
        assert_eq!(parse_i64(b"6.02e23"), None);
        assert_eq!(parse_u64(b"18446744073709551616"), None);
    }

    #[test]
    fn incomplete_numbers_are_rejected() {
        for input in [&b"1."[..], b"1e", b"1e+", b"-.1", b"01", b"-", b"-a"] {
            assert_eq!(skip_all(input), Err(ParseError::Malformed));
        }
    }

    #[test]
    fn literal_utf8_and_escape_boundaries_are_validated() {
        assert_eq!(string_eq(br"\udbff\udfff", b"\xF4\x8F\xBF\xBF"), Ok(true));
        let accepted: [&[u8]; 6] = [
            b"\xC2\x80",
            b"\xDF\xBF",
            b"\xE0\xA0\x80",
            b"\xED\x9F\xBF",
            b"\xF0\x90\x80\x80",
            b"\xF4\x8F\xBF\xBF",
        ];
        for raw in accepted {
            let mut storage = [0_u8; 6];
            let input = quoted(raw, &mut storage);
            let mut reader = Reader::new(input);
            assert_eq!(reader.read_required(), Ok(Token::String(raw)));
            assert_eq!(reader.value_start(), 0);
            assert_eq!(reader.read(), Ok(None));
        }
        let rejected: [&[u8]; 10] = [
            b"\"\xE0\x80\x80\"",
            b"\"\xED\xA0\x80\"",
            b"\"\xF4\x90\x80\x80\"",
            b"\"\xC2\"",
            b"\"\xE2\x82\"",
            b"\"\xF0\x90\x80\"",
            b"\"\x80\"",
            br#""\u123""#,
            br#""\u1234"#,
            br#""\q""#,
        ];
        for input in rejected {
            assert_eq!(skip_all(input), Err(ParseError::Malformed));
        }
        let mut reader = Reader::new(b" \n{\"key\" \t:  [true, null]}");
        assert_eq!(reader.read_required(), Ok(Token::BeginObject));
        assert_eq!(reader.value_start(), 2);
        assert_eq!(reader.read_required(), Ok(Token::Key(b"key")));
        assert_eq!(reader.value_start(), 2);
        assert_eq!(reader.read_required(), Ok(Token::BeginArray));
        assert_eq!(reader.value_start(), 13);
        assert_eq!(reader.read_required(), Ok(Token::Boolean(true)));
        assert_eq!(reader.value_start(), 14);
        assert_eq!(reader.read_required(), Ok(Token::Null));
        assert_eq!(reader.value_start(), 20);
    }

    #[test]
    fn closing_delimiters_and_unicode_escapes_keep_their_checks() {
        let rejected: [&[u8]; 10] =
            [b"", b"]", b"}", b"[}", b"{]", b"[]]", b"{}{}", b"[0,]", br#"{"a":0,}"#, b"0 1"];
        for input in rejected {
            assert_eq!(skip_all(input), Err(ParseError::Malformed));
        }
        let escapes: [&[u8]; 6] =
            [br"\q1234", br"\ud800", br"\udc00", br"\udfff", br"\ud800\ud7ff", br"\udbff\ue000"];
        for raw in escapes {
            assert_eq!(string_eq(raw, b""), Err(UnescapeError::Malformed));
            let mut storage = [0_u8; 16];
            assert_eq!(skip_all(quoted(raw, &mut storage)), Err(ParseError::Malformed));
        }
        assert_eq!(string_eq(br"\ud7ff", b"\xED\x9F\xBF"), Ok(true));
        assert_eq!(string_eq(br"\ue000", b"\xEE\x80\x80"), Ok(true));
        assert_eq!(string_eq(br"\ud800\udc00", b"\xF0\x90\x80\x80"), Ok(true));
        assert_eq!(string_eq(br"\udbff\udfff", b"\xF4\x8F\xBF\xBF"), Ok(true));
    }

    #[test]
    fn skip_value_reads_past_nested_values_only() {
        let mut reader = Reader::new(br#"[{"a":[1,{"b":2}]},3]"#);
        assert_eq!(reader.read_required(), Ok(Token::BeginArray));
        let first = reader.read_required().unwrap();
        assert_eq!(reader.skip_value(&first), Ok(()));
        assert_eq!(reader.depth(), 1);
        assert_eq!(reader.read_required(), Ok(Token::Number(b"3")));
        assert_eq!(reader.span(reader.value_start()), b"3");
        assert_eq!(reader.read_required(), Ok(Token::EndArray));
        assert_eq!(reader.read(), Ok(None));
    }
}
