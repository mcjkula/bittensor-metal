//! Integer conversions for AES-GCM arithmetic: narrowing truncations and length widening
//! in `const fn` where `From` is unavailable.

const _: () =
    assert!(usize::BITS <= u64::BITS, "lengths widen to the 64-bit message length of GCM");

/// Widens a length to the 64-bit message length of GCM.
pub(crate) const fn widen_usize_to_u64(len: usize) -> u64 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at most 64 bits wide, asserted above"
    )]
    let wide = len as u64;
    wide
}

/// The low 64 bits of `value`.
pub(crate) const fn truncate_u128_to_u64(value: u128) -> u64 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 64 bits are the result"
    )]
    let low = value as u64;
    low
}

/// The low 32 bits of `value`.
pub(crate) const fn truncate_u64_to_u32(value: u64) -> u32 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 32 bits are the result"
    )]
    let low = value as u32;
    low
}

/// The low 8 bits of `value`.
pub(crate) const fn truncate_u64_to_u8(value: u64) -> u8 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 8 bits are the result"
    )]
    let low = value as u8;
    low
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widen_usize_to_u64_keeps_the_value() {
        assert_eq!(widen_usize_to_u64(usize::MAX), u64::try_from(usize::MAX).unwrap());
        assert_eq!(widen_usize_to_u64(0), 0);
    }

    #[test]
    fn truncate_u128_to_u64_keeps_the_low_bits() {
        assert_eq!(truncate_u128_to_u64(u128::MAX), u64::MAX);
        assert_eq!(truncate_u128_to_u64((1 << 64) | 9), 9);
    }

    #[test]
    fn truncate_u64_to_u32_keeps_the_low_bits() {
        assert_eq!(truncate_u64_to_u32(u64::MAX), u32::MAX);
        assert_eq!(truncate_u64_to_u32((1 << 32) | 5), 5);
    }
}
