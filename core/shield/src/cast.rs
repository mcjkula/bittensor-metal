//! Integer conversions of the coefficient and authenticator arithmetic: low-bit truncation,
//! and the widening that a `const fn` cannot write with `From`.

const _: () =
    assert!(usize::BITS <= u64::BITS, "lengths widen to the 64-bit message length of Poly1305");

/// The low 16 bits of `value`, as a signed integer.
pub(crate) const fn truncate_i32_to_i16(value: i32) -> i16 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 16 bits are the result"
    )]
    let low = value as i16;
    low
}

/// The low 32 bits of `value`.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) const fn truncate_u64_to_u32(value: u64) -> u32 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 32 bits are the result"
    )]
    let low = value as u32;
    low
}

/// Widens a length to the 64-bit message length of Poly1305.
pub(crate) const fn widen_usize_to_u64(len: usize) -> u64 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at most 64 bits wide, asserted above"
    )]
    let wide = len as u64;
    wide
}

/// Widens a rank byte to a `usize`.
pub(crate) const fn widen_u8_to_usize(value: u8) -> usize {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and every u8 fits in usize"
    )]
    let wide = value as usize;
    wide
}

/// The low 32 bits of `value`.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) const fn truncate_u128_to_u32(value: u128) -> u32 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 32 bits are the result"
    )]
    let low = value as u32;
    low
}

/// The low 64 bits of `value`.
#[cfg(target_pointer_width = "64")]
pub(crate) const fn truncate_u128_to_u64(value: u128) -> u64 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 64 bits are the result"
    )]
    let low = value as u64;
    low
}

/// The low 8 bits of `value`.
pub(crate) const fn truncate_u32_to_u8(value: u32) -> u8 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 8 bits are the result"
    )]
    let low = value as u8;
    low
}

/// The low 8 bits of `value`.
#[cfg(target_pointer_width = "64")]
pub(crate) const fn truncate_u64_to_u8(value: u64) -> u8 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 8 bits are the result"
    )]
    let low = value as u8;
    low
}

/// Widens a coefficient to the width of its products.
pub(crate) const fn widen_i16_to_i32(value: i16) -> i32 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and every i16 is an i32"
    )]
    let wide = value as i32;
    wide
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_i32_to_i16_keeps_the_low_bits() {
        assert_eq!(truncate_i32_to_i16(0x0001_8000), i16::MIN);
        assert_eq!(truncate_i32_to_i16(-1), -1);
        assert_eq!(truncate_i32_to_i16(0x7FFF), i16::MAX);
    }

    #[cfg(not(target_pointer_width = "64"))]
    #[test]
    fn truncate_u64_to_u32_keeps_the_low_bits() {
        assert_eq!(truncate_u64_to_u32(u64::MAX), u32::MAX);
        assert_eq!(truncate_u64_to_u32((1 << 32) | 5), 5);
    }

    #[test]
    fn widen_usize_to_u64_keeps_the_value() {
        assert_eq!(widen_usize_to_u64(usize::MAX), u64::try_from(usize::MAX).unwrap());
        assert_eq!(widen_usize_to_u64(0), 0);
    }

    #[test]
    fn widen_u8_to_usize_keeps_the_value() {
        for value in [0, 1, 3, u8::MAX] {
            assert_eq!(widen_u8_to_usize(value), usize::from(value));
        }
    }

    #[cfg(not(target_pointer_width = "64"))]
    #[test]
    fn truncate_u128_to_u32_keeps_the_low_bits() {
        assert_eq!(truncate_u128_to_u32(u128::MAX), u32::MAX);
        assert_eq!(truncate_u128_to_u32((1 << 96) | 7), 7);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn truncate_u128_to_u64_keeps_the_low_bits() {
        assert_eq!(truncate_u128_to_u64(u128::MAX), u64::MAX);
        assert_eq!(truncate_u128_to_u64((1 << 64) | 7), 7);
    }

    #[test]
    fn truncate_u32_to_u8_keeps_the_low_bits() {
        assert_eq!(truncate_u32_to_u8(u32::MAX), u8::MAX);
        assert_eq!(truncate_u32_to_u8(0x1_0002), 2);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn truncate_u64_to_u8_keeps_the_low_bits() {
        assert_eq!(truncate_u64_to_u8(u64::MAX), u8::MAX);
        assert_eq!(truncate_u64_to_u8(0x1_0000_0002), 2);
    }

    #[test]
    fn widen_i16_to_i32_keeps_the_value() {
        for value in [i16::MIN, -1, 0, 1, i16::MAX] {
            assert_eq!(widen_i16_to_i32(value), i32::from(value));
        }
    }
}
