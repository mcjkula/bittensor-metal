//! Lowercase hexadecimal text, and its decoding from either case with an optional `0x` prefix.

/// The prefix JSON-RPC puts before hexadecimal data.
pub const PREFIX: &[u8] = b"0x";

/// Value of the hex digits `a` and `A`.
const TEN: u8 = 10;

/// Bits of one hex digit.
const NIBBLE_BITS: u32 = 4;

/// The low nibble of a byte.
const NIBBLE_MASK: u8 = 0x0F;

/// The largest nibble written as a decimal digit.
const LAST_DECIMAL: u8 = 9;

/// Shift that moves a byte's top bit to the bottom.
const SIGN_SHIFT: u32 = 7;

/// Distance from the character after `9` to `a`.
const LETTER_GAP: u8 = b'a' - b'9' - 1;

/// Bytes of one machine word for SWAR hex validation.
const WORD_BYTES: usize = size_of::<usize>();

/// High bit of every byte lane in a machine word.
const SWAR_HI: usize = usize::from_le_bytes([0x80; WORD_BYTES]);

/// ASCII case-folding bit repeated across every byte lane.
const SWAR_CASE: usize = usize::from_le_bytes([0x20; WORD_BYTES]);

/// `128 - b'0'` repeated across every byte lane.
const SWAR_GE_ZERO: usize = usize::from_le_bytes([0x80 - b'0'; WORD_BYTES]);

/// `127 - b'9'` repeated across every byte lane.
const SWAR_LE_NINE: usize = usize::from_le_bytes([0x7F - b'9'; WORD_BYTES]);

/// `128 - b'a'` repeated across every byte lane.
const SWAR_GE_A: usize = usize::from_le_bytes([0x80 - b'a'; WORD_BYTES]);

/// `127 - b'f'` repeated across every byte lane.
const SWAR_LE_F: usize = usize::from_le_bytes([0x7F - b'f'; WORD_BYTES]);

/// Shift from bit 6 (`0x40`, set on `'A'..='F'` and `'a'..='f'`, clear on `'0'..='9'`) to bit 0.
const ALPHA_BIT_SHIFT: u32 = 6;

/// Offset added to the low nibble of an ASCII hex letter (`'A'` is `0x41`, `1 + 9 = 10`).
const ALPHA_NIBBLE_OFFSET: u8 = 9;

/// The output does not hold the encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The output is shorter than twice the input.
    OutputTooSmall,
}

/// Reasons [`decode`] rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The text has an odd number of digits, or a byte that is not a hex digit.
    Malformed,
    /// The output is shorter than the decoded bytes.
    OutputTooSmall,
}

/// The value of the hex digit `character`, of either case.
#[must_use]
pub const fn digit(character: u8) -> Option<u8> {
    match character {
        b'0'..=b'9' => Some(character.wrapping_sub(b'0')),
        b'a'..=b'f' => Some(character.wrapping_sub(b'a').wrapping_add(TEN)),
        b'A'..=b'F' => Some(character.wrapping_sub(b'A').wrapping_add(TEN)),
        _ => None,
    }
}

/// The lowercase digit of `nibble`, below 16, without a branch on its value.
#[must_use]
pub const fn lowercase(nibble: u8) -> u8 {
    let letter = (LAST_DECIMAL.wrapping_sub(nibble) >> SIGN_SHIFT) & 1;
    b'0'.wrapping_add(nibble).wrapping_add(letter.wrapping_mul(LETTER_GAP))
}

/// Bytes of the encoding of `length` bytes, or `None` when that overflows `usize`.
#[must_use]
pub const fn encoded_len(length: usize) -> Option<usize> {
    length.checked_mul(2)
}

/// Writes the lowercase digits of `input` at the front of `output` and returns their count.
pub fn encode(input: &[u8], output: &mut [u8]) -> Result<usize, EncodeError> {
    let required = encoded_len(input.len()).ok_or(EncodeError::OutputTooSmall)?;
    let destination = output.get_mut(..required).ok_or(EncodeError::OutputTooSmall)?;
    // reason: `destination` holds exactly two digits for each byte of `input`.
    for ([high, low], &byte) in destination.as_chunks_mut::<2>().0.iter_mut().zip(input) {
        *high = lowercase(byte >> NIBBLE_BITS);
        *low = lowercase(byte & NIBBLE_MASK);
    }
    Ok(required)
}

/// The digits of `input` after an optional `0x` prefix.
#[must_use]
pub fn digits(input: &[u8]) -> &[u8] {
    input.strip_prefix(PREFIX).unwrap_or(input)
}

/// Bytes `input` decodes to, or `None` when it has an odd number of digits.
#[must_use]
pub fn decoded_len(input: &[u8]) -> Option<usize> {
    let text = digits(input);
    if !text.len().is_multiple_of(2) {
        return None;
    }
    Some(text.len() / 2)
}

/// Whether every lane of `word` holds an ASCII hex digit (`0-9`, `A-F`, or `a-f`).
const fn word_all(word: usize) -> bool {
    if (word & SWAR_HI) != 0 {
        return false;
    }
    let is_dec = word.wrapping_add(SWAR_GE_ZERO) & !word.wrapping_add(SWAR_LE_NINE) & SWAR_HI;
    let lower = word | SWAR_CASE;
    let is_alpha = lower.wrapping_add(SWAR_GE_A) & !lower.wrapping_add(SWAR_LE_F) & SWAR_HI;
    (is_dec | is_alpha) == SWAR_HI
}

/// Branchless nibble value of a validated ASCII hex digit (`0-9`, `A-F`, `a-f`).
const fn valid_nibble(character: u8) -> u8 {
    (character & NIBBLE_MASK)
        .wrapping_add((character >> ALPHA_BIT_SHIFT).wrapping_mul(ALPHA_NIBBLE_OFFSET))
}

/// Whether every byte of `text` is an ASCII hex digit.
pub(crate) fn all_valid(text: &[u8]) -> bool {
    let (chunks, tail) = text.as_chunks::<WORD_BYTES>();
    for chunk in chunks {
        if !word_all(usize::from_le_bytes(*chunk)) {
            return false;
        }
    }
    tail.iter().all(|&byte| digit(byte).is_some())
}

/// Decodes `input`, with an optional `0x` prefix, at the front of `output` and returns the count
/// of bytes written.
///
/// Odd length is checked first, then the output, then every digit; nothing is written on failure.
pub fn decode(input: &[u8], output: &mut [u8]) -> Result<usize, DecodeError> {
    let required = decoded_len(input).ok_or(DecodeError::Malformed)?;
    let destination = output.get_mut(..required).ok_or(DecodeError::OutputTooSmall)?;
    let text = digits(input);
    if !all_valid(text) {
        return Err(DecodeError::Malformed);
    }
    decode_valid(text, destination);
    Ok(required)
}

/// Writes the bytes of `text`, whose every byte is a hex digit, into `destination`.
pub fn decode_valid(text: &[u8], destination: &mut [u8]) {
    // reason: callers pass a destination of exactly one byte for each pair of digits.
    for (byte, &[high, low]) in destination.iter_mut().zip(text.as_chunks::<2>().0) {
        *byte = (valid_nibble(high) << NIBBLE_BITS) | valid_nibble(low);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_of_both_cases_decode_and_others_do_not() {
        assert_eq!(digit(b'0'), Some(0));
        assert_eq!(digit(b'f'), Some(15));
        assert_eq!(digit(b'A'), Some(10));
        assert_eq!(digit(b'g'), None);
        assert_eq!(digit(b'Z'), None);
        let mut encoded = [0_u8; 8];
        assert_eq!(encode(&[0x00, 0xAB, 0xCD, 0xFF], &mut encoded), Ok(8));
        assert_eq!(&encoded, b"00abcdff");
        let mut decoded = [0_u8; 4];
        assert_eq!(decode(b"0x00ABCdff", &mut decoded), Ok(4));
        assert_eq!(decoded, [0x00, 0xAB, 0xCD, 0xFF]);
        assert_eq!(decode(b"0g", &mut decoded), Err(DecodeError::Malformed));
        decoded = [0xA5; 4];
        assert_eq!(decode(b"00gg", &mut decoded), Err(DecodeError::Malformed));
        assert_eq!(decoded, [0xA5; 4]);
    }

    #[test]
    fn every_byte_round_trips_through_its_lowercase_digits() {
        for byte in 0_u8..=u8::MAX {
            let mut text = [0_u8; 2];
            assert_eq!(encode(&[byte], &mut text), Ok(2));
            let expected = [
                b"0123456789abcdef"[usize::from(byte >> 4_u32)],
                b"0123456789abcdef"[usize::from(byte & 0x0F)],
            ];
            assert_eq!(text, expected);
            let mut back = [0_u8; 1];
            assert_eq!(decode(&text, &mut back), Ok(1));
            assert_eq!(back, [byte]);
        }
    }

    #[test]
    fn every_character_outside_the_digits_is_rejected() {
        for character in 0_u8..=u8::MAX {
            let expected = character.is_ascii_hexdigit();
            assert_eq!(digit(character).is_some(), expected, "{character:#04x}");
        }
    }

    #[test]
    fn lengths_on_both_sides_of_the_output_bound() {
        let mut short = [0xA5_u8; 3];
        assert_eq!(encode(&[1, 2], &mut short), Err(EncodeError::OutputTooSmall));
        assert_eq!(short, [0xA5; 3]);
        let mut exact = [0_u8; 4];
        assert_eq!(encode(&[1, 2], &mut exact), Ok(4));
        let mut one = [0xA5_u8; 1];
        assert_eq!(decode(b"0102", &mut one), Err(DecodeError::OutputTooSmall));
        assert_eq!(one, [0xA5]);
        assert_eq!(decode(b"010", &mut exact), Err(DecodeError::Malformed));
        assert_eq!(decoded_len(b"0x"), Some(0));
        assert_eq!(decoded_len(b"0x0"), None);
        assert_eq!(encoded_len(usize::MAX), None);
    }
}
