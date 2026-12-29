//! The JSON values the result decoders share: typed tokens, hex text and decimal or hex integers,
//! each compared or decoded after JSON unescaping.

use crate::json::hex;
use crate::json::reader::{self, DecodedString, ParseError, Token, UnescapeError};
use crate::response::results::BytesDecodeError;

/// Base of decimal digits.
const DECIMAL_BASE: u128 = 10;

/// Base of hex digits.
const HEX_BASE: u64 = 16;

/// Bits of one hex digit.
const NIBBLE_BITS: u32 = 4;

/// The raw bytes of a string token.
pub(crate) const fn string<'input>(token: &Token<'input>) -> Result<&'input [u8], ParseError> {
    match *token {
        Token::String(raw) => Ok(raw),
        Token::BeginObject
        | Token::EndObject
        | Token::BeginArray
        | Token::EndArray
        | Token::Key(_)
        | Token::Number(_)
        | Token::Boolean(_)
        | Token::Null => Err(ParseError::Malformed),
    }
}

/// The raw bytes of a number token.
pub(crate) const fn number<'input>(token: &Token<'input>) -> Result<&'input [u8], ParseError> {
    match *token {
        Token::Number(raw) => Ok(raw),
        Token::BeginObject
        | Token::EndObject
        | Token::BeginArray
        | Token::EndArray
        | Token::Key(_)
        | Token::String(_)
        | Token::Boolean(_)
        | Token::Null => Err(ParseError::Malformed),
    }
}

/// Whether the raw key or string `raw` decodes to `expected`.
pub(crate) fn eq(raw: &[u8], expected: &[u8]) -> Result<bool, ParseError> {
    reader::string_eq(raw, expected).map_err(UnescapeError::into_parse)
}

/// The next decoded byte of `decoded`.
pub(crate) fn next(decoded: &mut DecodedString<'_>) -> Result<Option<u8>, ParseError> {
    decoded.next_byte().map_err(UnescapeError::into_parse)
}

/// Reads the `0x` that begins decoded hex text.
fn prefix(decoded: &mut DecodedString<'_>) -> Result<(), ParseError> {
    if next(decoded)? != Some(b'0') || next(decoded)? != Some(b'x') {
        return Err(ParseError::Malformed);
    }
    Ok(())
}

/// The value of the decoded hex digit `digit`, which must exist.
fn digit(character: Option<u8>) -> Result<u8, ParseError> {
    character.and_then(hex::digit).ok_or(ParseError::Malformed)
}

/// Whether an already-validated hex string is plain (`0x` + ASCII hex digits) or may contain
/// JSON escapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HexEncoding {
    /// Validated unescaped `0x`-prefixed ASCII hex digits.
    Plain,
    /// May contain JSON escape sequences.
    Escaped,
}

/// Bytes the `0x`-prefixed hex string `raw` decodes to, once every digit is checked, and whether
/// it was plain or escaped.
pub(crate) fn decoded_len_with_encoding(raw: &[u8]) -> Result<(usize, HexEncoding), ParseError> {
    if let Some(digits) = raw.strip_prefix(hex::PREFIX)
        && digits.len().is_multiple_of(2)
        && hex::all_valid(digits)
    {
        return Ok((digits.len() / 2, HexEncoding::Plain));
    }
    if !raw.contains(&b'\\') {
        return Err(ParseError::Malformed);
    }
    let mut decoded = DecodedString::new(raw);
    prefix(&mut decoded)?;
    let mut digits: usize = 0;
    // Bound: every pass decodes one byte from `raw` until exhausted.
    while let Some(character) = next(&mut decoded)? {
        let _: u8 = digit(Some(character))?;
        digits = digits.checked_add(1).ok_or(ParseError::Malformed)?;
    }
    if !digits.is_multiple_of(2) {
        return Err(ParseError::Malformed);
    }
    Ok((digits / 2, HexEncoding::Escaped))
}

/// Bytes the `0x`-prefixed hex string `raw` decodes to, once every digit is checked.
pub(crate) fn decoded_len(raw: &[u8]) -> Result<usize, ParseError> {
    let (len, _) = decoded_len_with_encoding(raw)?;
    Ok(len)
}

/// Decodes the already-validated `0x`-prefixed hex string `raw` into the front of `output` and
/// returns the bytes written.
pub(crate) fn decode_validated_hex(
    raw: &[u8],
    encoding: HexEncoding,
    output: &mut [u8],
) -> Result<usize, ParseError> {
    if encoding == HexEncoding::Plain
        && let Some(digits) = raw.strip_prefix(hex::PREFIX)
        && digits.len().is_multiple_of(2)
    {
        let len = digits.len() / 2;
        let destination = output.get_mut(..len).ok_or(ParseError::Malformed)?;
        hex::decode_valid(digits, destination);
        return Ok(len);
    }
    let len = decoded_len(raw)?;
    let destination = output.get_mut(..len).ok_or(ParseError::Malformed)?;
    decode_hex(raw, destination)?;
    Ok(len)
}

/// Decodes the `0x`-prefixed hex string `raw` into exactly `output`.
pub(crate) fn decode_hex(raw: &[u8], output: &mut [u8]) -> Result<(), ParseError> {
    if let Some(digits) = raw.strip_prefix(hex::PREFIX)
        && digits.len() == output.len().checked_mul(2).ok_or(ParseError::Malformed)?
        && hex::all_valid(digits)
    {
        hex::decode_valid(digits, output);
        return Ok(());
    }
    if !raw.contains(&b'\\') {
        return Err(ParseError::Malformed);
    }
    let mut decoded = DecodedString::new(raw);
    prefix(&mut decoded)?;
    for byte in output {
        let high = digit(next(&mut decoded)?)?;
        let low = digit(next(&mut decoded)?)?;
        *byte = (high << NIBBLE_BITS) | low;
    }
    if next(&mut decoded)?.is_some() {
        return Err(ParseError::Malformed);
    }
    Ok(())
}

/// Measures and decodes the `0x`-prefixed hex string `raw` into the front of `output`.
///
/// Validates all digits before checking `output.len()` or writing; returns
/// [`BytesDecodeError::OutputTooSmall`] without writing when `output` is shorter than the decoded
/// byte count.
pub(crate) fn decode_hex_into(raw: &[u8], output: &mut [u8]) -> Result<usize, BytesDecodeError> {
    if let Some(digits) = raw.strip_prefix(hex::PREFIX)
        && digits.len().is_multiple_of(2)
        && hex::all_valid(digits)
    {
        let len = digits.len() / 2;
        let destination =
            output.get_mut(..len).ok_or(BytesDecodeError::OutputTooSmall { required: len })?;
        hex::decode_valid(digits, destination);
        return Ok(len);
    }
    let len = decoded_len(raw)?;
    let destination =
        output.get_mut(..len).ok_or(BytesDecodeError::OutputTooSmall { required: len })?;
    decode_hex(raw, destination)?;
    Ok(len)
}

/// The `N` bytes the `0x`-prefixed hex string `raw` holds.
pub(crate) fn fixed_hex<const N: usize>(raw: &[u8]) -> Result<[u8; N], ParseError> {
    let mut bytes = [0_u8; N];
    decode_hex(raw, &mut bytes)?;
    Ok(bytes)
}

/// The `u64` of a `0x`-prefixed hex string of at least one digit.
pub(crate) fn hex_u64(raw: &[u8]) -> Result<u64, ParseError> {
    let mut decoded = DecodedString::new(raw);
    prefix(&mut decoded)?;
    let mut value: u64 = 0;
    let mut character = next(&mut decoded)?;
    if character.is_none() {
        return Err(ParseError::Malformed);
    }
    // Bound: every pass decodes one byte from `raw` until exhausted or overflow.
    while let Some(present) = character {
        let nibble = digit(Some(present))?;
        value = value
            .checked_mul(HEX_BASE)
            .and_then(|shifted| shifted.checked_add(u64::from(nibble)))
            .ok_or(ParseError::Malformed)?;
        character = next(&mut decoded)?;
    }
    Ok(value)
}

/// The unsigned integer a number token, or a string token of decimal digits, holds, below or at
/// `max`.
pub(crate) fn uint(token: &Token<'_>, max: u128) -> Result<u128, ParseError> {
    let raw = match *token {
        Token::Number(raw) | Token::String(raw) => raw,
        Token::BeginObject
        | Token::EndObject
        | Token::BeginArray
        | Token::EndArray
        | Token::Key(_)
        | Token::Boolean(_)
        | Token::Null => return Err(ParseError::Malformed),
    };
    if raw.is_empty() {
        return Err(ParseError::Malformed);
    }
    let mut decoded = DecodedString::new(raw);
    let mut value: u128 = 0;
    // Bound: every pass decodes one byte from `raw` until exhausted or overflow.
    while let Some(character) = next(&mut decoded)? {
        if !character.is_ascii_digit() {
            return Err(ParseError::Malformed);
        }
        let digit_value = u128::from(character.wrapping_sub(b'0'));
        value = value
            .checked_mul(DECIMAL_BASE)
            .and_then(|shifted| shifted.checked_add(digit_value))
            .filter(|&sum| sum <= max)
            .ok_or(ParseError::Malformed)?;
    }
    Ok(value)
}

/// `raw` when it holds no escape.
pub(crate) fn plain_string(raw: &[u8]) -> Result<&[u8], ParseError> {
    if raw.contains(&b'\\') {
        return Err(ParseError::Malformed);
    }
    Ok(raw)
}
