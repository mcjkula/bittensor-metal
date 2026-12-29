//! Fixed-width primitives: little-endian integers, byte arrays and booleans.

use core::convert::identity;
use core::error::Error;
use core::fmt;

use crate::output::EncodeError;

/// Bytes of a 128-bit integer, carried as its little-endian bytes.
pub const U128_BYTES: usize = 16;

/// Bytes of a 256-bit integer, carried as its little-endian bytes.
pub const U256_BYTES: usize = 32;

/// Fixed-width byte array operations backing [`Primitive::Wire`].
pub trait WireBytes: Copy {
    /// Splits one wire form off the front of `input`.
    fn split_from(input: &[u8]) -> Option<(Self, &[u8])>;

    /// Cuts `bytes` into whole wire forms and the bytes left over.
    fn slice_chunks(bytes: &[u8]) -> (&[Self], &[u8]);

    /// Cuts `bytes` into whole writable wire forms and the bytes left over.
    fn slice_chunks_mut(bytes: &mut [u8]) -> (&mut [Self], &mut [u8]);
}

impl<const N: usize> WireBytes for [u8; N] {
    // laws: unverified -- splits slice prefix via slice::split_first_chunk
    fn split_from(input: &[u8]) -> Option<(Self, &[u8])> {
        let (&wire, rest) = input.split_first_chunk::<N>()?;
        Some((wire, rest))
    }

    // laws: unverified -- views slice chunks via slice::as_chunks
    fn slice_chunks(bytes: &[u8]) -> (&[Self], &[u8]) {
        bytes.as_chunks::<N>()
    }

    // laws: unverified -- views mutable slice chunks via slice::as_chunks_mut
    fn slice_chunks_mut(bytes: &mut [u8]) -> (&mut [Self], &mut [u8]) {
        bytes.as_chunks_mut::<N>()
    }
}

/// A value of fixed width whose wire form is its little-endian bytes.
pub trait Primitive: Copy {
    /// The wire form: an array of the value's width.
    type Wire: WireBytes;

    /// The value of a wire form.
    fn from_wire(wire: Self::Wire) -> Self;

    /// The wire form of the value.
    fn to_wire(self) -> Self::Wire;

    // laws: unverified -- delegates slice prefix split to WireBytes::split_from
    /// Splits the wire form of one value off the front of `input`.
    fn split_wire(input: &[u8]) -> Option<(Self::Wire, &[u8])> {
        Self::Wire::split_from(input)
    }

    // laws: unverified -- delegates slice chunking to WireBytes::slice_chunks
    /// Cuts `bytes` into whole wire forms and the bytes left over.
    fn wires(bytes: &[u8]) -> (&[Self::Wire], &[u8]) {
        Self::Wire::slice_chunks(bytes)
    }

    // laws: unverified -- delegates mutable slice chunking to WireBytes::slice_chunks_mut
    /// Cuts `bytes` into whole writable wire forms and the bytes left over.
    fn wires_mut(bytes: &mut [u8]) -> (&mut [Self::Wire], &mut [u8]) {
        Self::Wire::slice_chunks_mut(bytes)
    }
}

/// Implements [`Primitive`] for a closed list of types, each by its width.
macro_rules! primitive {
    ($($kind:ty, $from:path, $to:path;)*) => {$(
        impl Primitive for $kind {
            type Wire = [u8; size_of::<$kind>()];

            fn from_wire(wire: Self::Wire) -> Self {
                $from(wire)
            }

            fn to_wire(self) -> Self::Wire {
                $to(self)
            }
        }
    )*};
}

primitive! {
    u8, u8::from_le_bytes, u8::to_le_bytes;
    u16, u16::from_le_bytes, u16::to_le_bytes;
    u32, u32::from_le_bytes, u32::to_le_bytes;
    u64, u64::from_le_bytes, u64::to_le_bytes;
    u128, u128::from_le_bytes, u128::to_le_bytes;
    i8, i8::from_le_bytes, i8::to_le_bytes;
    i16, i16::from_le_bytes, i16::to_le_bytes;
    i32, i32::from_le_bytes, i32::to_le_bytes;
    i64, i64::from_le_bytes, i64::to_le_bytes;
    i128, i128::from_le_bytes, i128::to_le_bytes;
    [u8; U128_BYTES], identity, identity;
    [u8; U256_BYTES], identity, identity;
}

/// Reasons [`decode`] rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveError {
    /// The input is shorter than the value.
    UnexpectedEnd,
}

impl fmt::Display for PrimitiveError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::UnexpectedEnd => "input ended before the SCALE primitive completed",
        })
    }
}

impl Error for PrimitiveError {}

/// Reasons [`decode_bool`] rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolError {
    /// The byte is neither 0 nor 1.
    Malformed,
    /// The input is empty.
    UnexpectedEnd,
}

impl fmt::Display for BoolError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "SCALE boolean byte is neither 0 nor 1",
            Self::UnexpectedEnd => "input ended before the SCALE boolean byte",
        })
    }
}

impl Error for BoolError {}

// laws: unverified -- generic Primitive parameter delegates to slice chunk splitting
/// Decodes one value from the front of `input`, and returns it with the rest.
pub fn decode<T: Primitive>(input: &[u8]) -> Result<(T, &[u8]), PrimitiveError> {
    let Some((wire, rest)) = T::split_wire(input) else {
        return Err(PrimitiveError::UnexpectedEnd);
    };
    Ok((T::from_wire(wire), rest))
}

// laws: unverified -- generic Primitive parameter delegates to mutable slice chunk splitting
/// Encodes `value` at the front of `output`, and returns the number of bytes written.
pub fn encode_into<T: Primitive>(value: T, output: &mut [u8]) -> Result<usize, EncodeError> {
    let (slots, _) = T::wires_mut(output);
    let Some(slot) = slots.first_mut() else { return Err(EncodeError::OutputTooSmall) };
    *slot = value.to_wire();
    Ok(size_of::<T::Wire>())
}

/// Reasons a fixed-size byte array copy fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrayLenError {
    /// The source is longer than the destination.
    SourceLonger,
    /// The source is shorter than the destination.
    SourceShorter,
}

impl fmt::Display for ArrayLenError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::SourceLonger => "source slice is longer than the destination array",
            Self::SourceShorter => "source slice is shorter than the destination array",
        })
    }
}

impl Error for ArrayLenError {}

// laws: unverified -- copies bytes across slices via slice::copy_from_slice
/// Copies `source` into `output` when both hold the same number of bytes.
pub fn try_copy_array(source: &[u8], output: &mut [u8]) -> Result<(), ArrayLenError> {
    if source.len() > output.len() {
        return Err(ArrayLenError::SourceLonger);
    }
    if source.len() < output.len() {
        return Err(ArrayLenError::SourceShorter);
    }
    #[expect(clippy::disallowed_methods, reason = "source and output lengths were compared equal")]
    output.copy_from_slice(source);
    Ok(())
}

// laws: unverified -- writes low chunk via slice::first_chunk_mut
/// Widens `value` to a little-endian byte array of `BYTES` bytes: `value` in the low bytes,
/// zeros above.
#[must_use]
pub fn widen_u64<const BYTES: usize>(value: u64) -> [u8; BYTES] {
    const { assert!(BYTES >= size_of::<u64>(), "widening target must hold at least a u64") };
    let mut bytes = [0_u8; BYTES];
    if let Some(low) = bytes.first_chunk_mut::<{ size_of::<u64>() }>() {
        *low = value.to_le_bytes();
    }
    bytes
}

// laws: unverified -- splits prefix chunk via slice::split_first_chunk
/// Narrows a little-endian byte slice to a `u64` when every byte above the low eight is zero.
#[must_use]
pub fn narrow_u64(bytes: &[u8]) -> Option<u64> {
    let (low, high) = bytes.split_first_chunk::<{ size_of::<u64>() }>()?;
    if high.iter().any(|&byte| byte != 0) {
        return None;
    }
    Some(u64::from_le_bytes(*low))
}

/// The boolean a byte encodes, if it encodes one.
#[must_use]
pub const fn bool_from_byte(byte: u8) -> Option<bool> {
    match byte {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

// laws: unverified -- splits slice via slice::split_first
/// Decodes one boolean from the front of `input`, and returns it with the rest.
pub const fn decode_bool(input: &[u8]) -> Result<(bool, &[u8]), BoolError> {
    let Some((&byte, rest)) = input.split_first() else { return Err(BoolError::UnexpectedEnd) };
    let Some(value) = bool_from_byte(byte) else { return Err(BoolError::Malformed) };
    Ok((value, rest))
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;

    #[test]
    fn u32_vector() {
        let mut buffer = [0_u8; 4];
        assert_eq!(encode_into(0x1234_5678_u32, &mut buffer), Ok(4));
        assert_eq!(buffer, [0x78, 0x56, 0x34, 0x12]);
        assert_eq!(decode::<u32>(&buffer), Ok((0x1234_5678, &[][..])));
    }

    #[test]
    fn signed_integers_use_twos_complement_little_endian() {
        let mut buffer = [0_u8; 8];
        assert_eq!(encode_into(-2_i64, &mut buffer), Ok(8));
        assert_eq!(buffer, [0xFE, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(decode::<i16>(&[0x00, 0x80]), Ok((i16::MIN, &[][..])));
        assert_eq!(decode::<i8>(&[0xFF, 0x01]), Ok((-1, &[0x01][..])));
    }

    #[test]
    fn bool_accepts_exactly_zero_and_one() {
        for byte in 0..=u8::MAX {
            let expected = match byte {
                0 => Ok((false, &[0xAA][..])),
                1 => Ok((true, &[0xAA][..])),
                _ => Err(BoolError::Malformed),
            };
            assert_eq!(decode_bool(&[byte, 0xAA]), expected, "{byte}");
        }
        assert_eq!(decode_bool(&[]), Err(BoolError::UnexpectedEnd));
    }

    #[test]
    fn truncated_primitives_report_end_of_input() {
        assert_eq!(decode::<u32>(&[1, 2, 3]), Err(PrimitiveError::UnexpectedEnd));
        assert_eq!(
            decode::<[u8; U256_BYTES]>(&[0; U256_BYTES - 1]),
            Err(PrimitiveError::UnexpectedEnd)
        );
    }

    #[test]
    fn wide_primitives_preserve_exact_little_endian_bytes() {
        let negative_one = [0xFF_u8; U128_BYTES];
        let mut buffer = [0_u8; U128_BYTES];
        assert_eq!(encode_into(negative_one, &mut buffer), Ok(U128_BYTES));
        assert_eq!(decode::<[u8; U128_BYTES]>(&buffer), Ok((negative_one, &[][..])));
    }

    #[test]
    fn u256_and_i256_use_explicit_little_endian_wire_order() {
        let unsigned: [u8; U256_BYTES] = [
            0x20, 0x1F, 0x1E, 0x1D, 0x1C, 0x1B, 0x1A, 0x19, 0x18, 0x17, 0x16, 0x15, 0x14, 0x13,
            0x12, 0x11, 0x10, 0x0F, 0x0E, 0x0D, 0x0C, 0x0B, 0x0A, 0x09, 0x08, 0x07, 0x06, 0x05,
            0x04, 0x03, 0x02, 0x01,
        ];
        let mut signed = [0xFF_u8; U256_BYTES];
        let [low @ .., _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] =
            &mut signed;
        *low = [0xF8, 0xF8, 0xF9, 0xFA, 0xFB, 0xFC, 0xFD, 0xFE];
        let mut buffer = [0_u8; 2 * U256_BYTES];
        assert_eq!(encode_into(unsigned, &mut buffer), Ok(U256_BYTES));
        let Some((_, upper)) = buffer.split_at_mut_checked(U256_BYTES) else {
            panic!("two values fit")
        };
        assert_eq!(encode_into(signed, upper), Ok(U256_BYTES));
        assert_eq!(buffer.first(), Some(&0x20));
        assert_eq!(buffer.get(31), Some(&0x01));
        assert_eq!(buffer.get(32), Some(&0xF8));
        assert_eq!(buffer.get(39), Some(&0xFE));
        assert_eq!(buffer.last(), Some(&0xFF));
        let Ok((first, rest)) = decode::<[u8; U256_BYTES]>(&buffer) else {
            panic!("two values fit")
        };
        assert_eq!(first, unsigned);
        assert_eq!(decode::<[u8; U256_BYTES]>(rest), Ok((signed, &[][..])));
    }

    #[test]
    fn widen_and_narrow_u64_round_trip_at_u64_u128_and_u256_widths() {
        let value = 0x0123_4567_89AB_CDEF_u64;
        let wide8 = widen_u64::<8>(value);
        let wide16 = widen_u64::<U128_BYTES>(value);
        let wide32 = widen_u64::<U256_BYTES>(value);
        assert_eq!(wide8, value.to_le_bytes());
        assert_eq!(narrow_u64(&wide8), Some(value));
        assert_eq!(narrow_u64(&wide16), Some(value));
        assert_eq!(narrow_u64(&wide32), Some(value));
    }

    #[test]
    fn encoding_into_a_short_output_writes_nothing() {
        let mut output = [0xA5_u8; 7];
        assert_eq!(encode_into(u64::MAX, &mut output), Err(EncodeError::OutputTooSmall));
        assert_eq!(output, [0xA5; 7]);
        assert_eq!(encode_into(0_u8, &mut []), Err(EncodeError::OutputTooSmall));
    }

    #[test]
    fn random_inputs_decode_a_u64_exactly_when_eight_bytes_remain() {
        let mut random = SplitMix64::new(0x9121_0000_0000_0001);
        for _ in 0..10_000_u32 {
            let mut buffer = [0_u8; 12];
            for byte in &mut buffer {
                *byte = random.draw().to_le_bytes()[0];
            }
            let len = usize::try_from(random.draw().checked_rem(13).unwrap_or(0)).unwrap_or(0);
            let input = buffer.get(..len).unwrap_or(&[]);
            match decode::<u64>(input) {
                Ok((value, rest)) => {
                    assert_eq!(rest.len(), len - 8);
                    let mut written = [0_u8; 8];
                    assert_eq!(encode_into(value, &mut written), Ok(8));
                    assert_eq!(input.get(..8), Some(&written[..]));
                }
                Err(PrimitiveError::UnexpectedEnd) => assert!(len < 8),
            }
        }
    }
}
