//! Integer conversions that the type system calls lossy but the bounds make exact.

const _: () = assert!(usize::BITS >= u32::BITS, "metadata offsets and counts are 32 bits wide");
const _: () = assert!(usize::BITS <= u128::BITS, "a length widens to a compact integer");

/// Widens a 32-bit count, offset or type id to an index.
pub(crate) const fn widen_u32_to_usize(value: u32) -> usize {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at least 32 bits wide, asserted above"
    )]
    let wide = value as usize;
    wide
}

/// Widens a length to the integer a compact encodes.
pub(crate) const fn widen_usize_to_u128(value: usize) -> u128 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not implemented, and usize is at most 128 bits wide, asserted above"
    )]
    let wide = value as u128;
    wide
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

/// Widens a byte to a 32-bit count.
pub(crate) const fn widen_u8_to_u32(value: u8) -> u32 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and the cast widens"
    )]
    let wide = value as u32;
    wide
}

/// Widens a byte to an index.
pub(crate) const fn widen_u8_to_usize(value: u8) -> usize {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and the cast widens"
    )]
    let wide = value as usize;
    wide
}
