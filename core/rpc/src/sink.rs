//! The two passes of text a request encoder makes: one that counts the bytes and one that writes
//! them into an output of exactly that length, through a single concrete state so encoders compile
//! once rather than twice.

use crate::json::hex;

/// Base of decimal digits.
const DECIMAL_BASE: u64 = 10;

/// Digits of `u64::MAX` in decimal.
const MAX_DECIMAL_DIGITS: usize = 20;

/// Digits of `u64::MAX` in hexadecimal.
const MAX_HEX_DIGITS: usize = 16;

/// Bytes of the UTF-8 encoding of any scalar.
const MAX_UTF8_BYTES: usize = 4;

/// Bits of one hex digit.
const NIBBLE_BITS: u32 = 4;

/// The low nibble of a byte.
const NIBBLE_MASK: u8 = 0x0F;

// laws: unverified -- derived Debug formats inner output slice through fmt::Write
/// Concrete state of a counting or writing pass.
#[derive(Debug)]
pub(crate) struct Sink<'output> {
    /// Remaining output buffer when writing, or `None` when counting only.
    output: Option<&'output mut [u8]>,
    /// Bytes counted so far, or `None` once the count overflows `usize`.
    written: Option<usize>,
}

impl<'output> Sink<'output> {
    /// A counting pass starting at zero.
    pub(crate) const fn measure() -> Self {
        Self { output: None, written: Some(0) }
    }

    /// A writing pass over `output` from its start.
    pub(crate) const fn write(output: &'output mut [u8]) -> Self {
        Self { output: Some(output), written: Some(0) }
    }

    /// The total bytes counted, or `None` when the count overflowed.
    pub(crate) const fn total(&self) -> Option<usize> {
        self.written
    }

    /// Appends `value`.
    pub(crate) fn bytes(&mut self, value: &[u8]) {
        self.add(Some(value.len()));
        if let Some(destination) = self.take(value.len()) {
            #[expect(
                clippy::disallowed_methods,
                reason = "`take` returned a slice of exact length `value.len()`"
            )]
            destination.copy_from_slice(value);
        }
    }

    /// Appends the lowercase hex digits of `value`, two for each byte.
    pub(crate) fn hex(&mut self, value: &[u8]) {
        let count = hex::encoded_len(value.len());
        self.add(count);
        let Some(count) = count else { return };
        let Some(destination) = self.take(count) else { return };
        hex::encode_into(value, destination);
    }

    /// Appends `value` with ASCII lowercase letters folded to uppercase.
    pub(crate) fn ascii_uppercase(&mut self, value: &[u8]) {
        self.add(Some(value.len()));
        if let Some(destination) = self.take(value.len()) {
            // reason: `take` returned a slice of exact length `value.len()`.
            for (slot, &byte) in destination.iter_mut().zip(value) {
                *slot = byte.to_ascii_uppercase();
            }
        }
    }

    /// Appends the UTF-8 encoding of `scalar`.
    pub(crate) fn char(&mut self, scalar: char) {
        if self.output.is_none() {
            self.add(Some(scalar.len_utf8()));
            return;
        }
        let mut encoded = [0_u8; MAX_UTF8_BYTES];
        self.bytes(scalar.encode_utf8(&mut encoded).as_bytes());
    }

    /// Appends one byte.
    pub(crate) fn byte(&mut self, value: u8) {
        self.bytes(&[value]);
    }

    /// Appends the high and the low lowercase hex digit of `value`.
    pub(crate) fn hex_byte(&mut self, value: u8) {
        self.bytes(&[hex::lowercase(value >> NIBBLE_BITS), hex::lowercase(value & NIBBLE_MASK)]);
    }

    /// Appends `value` in decimal without leading zeros.
    pub(crate) fn decimal(&mut self, value: u64) {
        if self.output.is_none() {
            let mut digits: usize = 1;
            let mut remaining = value;
            // Bound: divides `u64` by `DECIMAL_BASE` at most 19 times.
            while remaining >= DECIMAL_BASE {
                remaining /= DECIMAL_BASE;
                digits = digits.saturating_add(1);
            }
            self.add(Some(digits));
            return;
        }
        let mut digits = [0_u8; MAX_DECIMAL_DIGITS];
        let mut used: usize = 0;
        let mut remaining = value;
        for slot in digits.iter_mut().rev() {
            let [low, ..] = (remaining % DECIMAL_BASE).to_le_bytes();
            *slot = b'0'.wrapping_add(low);
            used = used.saturating_add(1);
            remaining /= DECIMAL_BASE;
            if remaining == 0 {
                break;
            }
        }
        self.bytes(digits.get(MAX_DECIMAL_DIGITS.saturating_sub(used)..).unwrap_or(&[]));
    }

    /// Appends `value`, which is not zero, in lowercase hexadecimal without leading zeros.
    pub(crate) fn hex_digits(&mut self, value: u64) {
        if self.output.is_none() {
            let digits = usize::try_from(value.bit_width().div_ceil(NIBBLE_BITS)).unwrap_or(0);
            self.add(Some(digits));
            return;
        }
        let mut digits = [0_u8; MAX_HEX_DIGITS];
        let mut used: usize = 0;
        let mut remaining = value;
        for slot in digits.iter_mut().rev() {
            if remaining == 0 {
                break;
            }
            let [low, ..] = remaining.to_le_bytes();
            *slot = hex::lowercase(low & NIBBLE_MASK);
            used = used.saturating_add(1);
            remaining >>= NIBBLE_BITS;
        }
        self.bytes(digits.get(MAX_HEX_DIGITS.saturating_sub(used)..).unwrap_or(&[]));
    }

    /// Adds `count` bytes to the running total.
    const fn add(&mut self, count: Option<usize>) {
        self.written = match (self.written, count) {
            (Some(total), Some(count)) => total.checked_add(count),
            _ => None,
        };
    }

    /// Takes the next `count` bytes of the output when writing and enough space remains.
    fn take(&mut self, count: usize) -> Option<&'output mut [u8]> {
        self.output.as_mut()?.split_off_mut(..count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes with `write` into a measured output and returns it with its length.
    fn written<F: Fn(&mut Sink<'_>)>(write: F) -> ([u8; 64], usize) {
        let mut measure = Sink::measure();
        write(&mut measure);
        let len = measure.total().unwrap();
        let mut output = [0_u8; 64];
        let mut exact = Sink::write(&mut output[..len]);
        write(&mut exact);
        (output, len)
    }

    #[test]
    fn decimal_writes_both_ends_of_u64() {
        for (value, expected) in [
            (0, &b"0"[..]),
            (1, b"1"),
            (9, b"9"),
            (10, b"10"),
            (99, b"99"),
            (100, b"100"),
            (9_999_999_999_999_999_999, b"9999999999999999999"),
            (10_000_000_000_000_000_000, b"10000000000000000000"),
            (u64::MAX, b"18446744073709551615"),
        ] {
            let (output, len) = written(|sink| sink.decimal(value));
            assert_eq!(&output[..len], expected);
        }
    }

    #[test]
    fn hex_digits_drop_leading_zeros() {
        for (value, expected) in [
            (0, &b""[..]),
            (1, b"1"),
            (0x0F, b"f"),
            (0x10, b"10"),
            (0xFF, b"ff"),
            (0x100, b"100"),
            (u64::MAX, b"ffffffffffffffff"),
        ] {
            let (output, len) = written(|sink| sink.hex_digits(value));
            assert_eq!(&output[..len], expected);
        }
    }

    #[test]
    fn measure_saturates_to_none_on_overflow() {
        let mut measure = Sink::measure();
        measure.add(Some(usize::MAX));
        assert_eq!(measure.total(), Some(usize::MAX));
        measure.bytes(b"a");
        assert_eq!(measure.total(), None);
        measure.bytes(b"");
        assert_eq!(measure.total(), None);
    }

    #[test]
    fn exact_writes_nothing_past_its_output() {
        let mut output = [0xA5_u8; 2];
        let mut exact = Sink::write(&mut output);
        exact.bytes(b"abc");
        exact.bytes(b"de");
        exact.hex(&[0xFF, 0xFF]);
        assert_eq!(output, *b"de");
    }
}
