//! Integer conversions that the type system calls lossy but the bounds make exact.

const _: () = assert!(usize::BITS >= u32::BITS, "SCALE lengths are 32 bits wide and index memory");

/// Widens a 32-bit SCALE length to an index.
pub(crate) const fn widen_u32_to_usize(value: u32) -> usize {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at least 32 bits wide, asserted above"
    )]
    let wide = value as usize;
    wide
}

/// The low eight bits of `value`.
pub(crate) const fn truncate_u128_to_u8(value: u128) -> u8 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 8 bits are the result"
    )]
    let low = value as u8;
    low
}

/// The low eight bits of `value`.
pub(crate) const fn truncate_u32_to_u8(value: u32) -> u8 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 8 bits are the result"
    )]
    let low = value as u8;
    low
}

/// The low sixteen bits of `value`.
pub(crate) const fn truncate_u128_to_u16(value: u128) -> u16 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 16 bits are the result"
    )]
    let low = value as u16;
    low
}

/// The low thirty-two bits of `value`.
pub(crate) const fn truncate_u128_to_u32(value: u128) -> u32 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: the low 32 bits are the result"
    )]
    let low = value as u32;
    low
}
