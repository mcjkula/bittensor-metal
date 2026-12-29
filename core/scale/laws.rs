//! Universal laws for SCALE compact length bounds, fixed-width wire bijections, booleans, and error conversions.

use bittensor_scale::compact::{self, CompactError};
use bittensor_scale::primitive::{self, Primitive};
use bittensor_scale::sequence::{self, ElementsError, LengthError, SequenceError, StrError};

/// `sequence::byte_len_for` with fixed element widths matches compact prefix plus exact payload bytes.
pub fn sequence_byte_len_for_matches_prefix_plus_payload(length: u16) {
    let len = usize::from(length);
    let expected = compact::byte_len(u128::from(length)) + len * 4;
    assert_eq!(sequence::byte_len_for(4, len), Ok(expected));
    assert_eq!(sequence::byte_len_for(usize::MAX, 2), Err(LengthError::TooLong));
}

/// `compact::byte_len` is monotonic in its mode thresholds and bounded by `1..=MAX_ENCODED_BYTES`.
pub fn compact_byte_len_matches_mode_bounds(value: u128) {
    let len = compact::byte_len(value);
    assert!((1..=compact::MAX_ENCODED_BYTES).contains(&len));
    if value <= 0x3F {
        assert_eq!(len, 1);
    } else if value <= 0x3FFF {
        assert_eq!(len, 2);
    } else if value <= 0x3FFF_FFFF {
        assert_eq!(len, 4);
    } else {
        assert!((5..=compact::MAX_ENCODED_BYTES).contains(&len));
    }
}

/// `primitive::bool_from_byte` maps `0` to `false`, `1` to `true`, and rejects every other byte.
pub fn bool_from_byte_partitions_all_bytes(byte: u8) {
    match primitive::bool_from_byte(byte) {
        Some(false) => assert_eq!(byte, 0),
        Some(true) => assert_eq!(byte, 1),
        None => assert!(byte > 1),
    }
}

/// `Primitive::to_wire` and `Primitive::from_wire` are exact bijections for every unsigned integer width.
pub fn unsigned_primitive_wire_round_trips(
    a: u8,
    b: u16,
    c: u32,
    d: u64,
    e: u128,
) {
    assert_eq!(u8::from_wire(a.to_wire()), a);
    assert_eq!(u16::from_wire(b.to_wire()), b);
    assert_eq!(u32::from_wire(c.to_wire()), c);
    assert_eq!(u64::from_wire(d.to_wire()), d);
    assert_eq!(u128::from_wire(e.to_wire()), e);
}

/// `Primitive::to_wire` and `Primitive::from_wire` are exact bijections for every signed integer width.
pub fn signed_primitive_wire_round_trips(
    a: i8,
    b: i16,
    c: i32,
    d: i64,
    e: i128,
) {
    assert_eq!(i8::from_wire(a.to_wire()), a);
    assert_eq!(i16::from_wire(b.to_wire()), b);
    assert_eq!(i32::from_wire(c.to_wire()), c);
    assert_eq!(i64::from_wire(d.to_wire()), d);
    assert_eq!(i128::from_wire(e.to_wire()), e);
}

/// `Primitive::to_wire` and `Primitive::from_wire` are identities for 128-bit and 256-bit byte arrays.
pub fn wide_array_primitive_wire_round_trips(
    a: [u8; primitive::U128_BYTES],
    b: [u8; primitive::U256_BYTES],
) {
    assert_eq!(<[u8; primitive::U128_BYTES]>::from_wire(a.to_wire()), a);
    assert_eq!(<[u8; primitive::U256_BYTES]>::from_wire(b.to_wire()), b);
}

/// Sequence error `From` impls preserve their inner error without loss.
pub fn sequence_error_from_impls_preserve_inner(compact_err: CompactError, seq_err: SequenceError) {
    assert_eq!(SequenceError::from(compact_err), SequenceError::MalformedLength(compact_err));
    assert_eq!(ElementsError::from(seq_err), ElementsError::MalformedSequence(seq_err));
    assert_eq!(StrError::from(seq_err), StrError::MalformedSequence(seq_err));
}
