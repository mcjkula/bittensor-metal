//! Integer conversions that the type system calls lossy but the bounds make exact.

const _: () = assert!(usize::BITS >= u32::BITS, "bit counts widen to lengths");

const _: () = assert!(
    usize::BITS <= u64::BITS,
    "lengths widen to the 64-bit and 128-bit message lengths of the hashes"
);

/// Widens a length to a 64-bit message length.
pub(crate) const fn widen_usize_to_u64(len: usize) -> u64 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at most 64 bits wide, asserted above"
    )]
    let wide = len as u64;
    wide
}

/// Widens a length to a 128-bit message length.
pub(crate) const fn widen_usize_to_u128(len: usize) -> u128 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at most 64 bits wide, asserted above"
    )]
    let wide = len as u128;
    wide
}

/// Narrows a length bounded by a block or round count to `u32`.
pub(crate) const fn truncate_usize_to_u32(len: usize) -> u32 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "truncation: callers pass a small bounded block length or round index"
    )]
    let narrow = len as u32;
    narrow
}

/// Widens a bit count to a count of levels or positions.
pub(crate) const fn widen_u32_to_usize(value: u32) -> usize {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at least 32 bits wide, asserted above"
    )]
    let wide = value as usize;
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

/// The low signed 32 bits of `value`.
#[inline]
pub(crate) const fn truncate_i64_to_i32(value: i64) -> i32 {
    truncate_u64_to_u32(value.cast_unsigned()).cast_signed()
}

/// The low 16 bits of `value`.
#[inline]
pub(crate) const fn truncate_u32_to_u16(value: u32) -> u16 {
    let [byte0, byte1, ..] = value.to_le_bytes();
    u16::from_le_bytes([byte0, byte1])
}

/// The low 8 bits of `value`.
#[inline]
pub(crate) const fn truncate_u32_to_u8(value: u32) -> u8 {
    let [byte0, ..] = value.to_le_bytes();
    byte0
}

/// The low signed 8 bits of `value`.
#[inline]
pub(crate) const fn truncate_u32_to_i8(value: u32) -> i8 {
    truncate_u32_to_u8(value).cast_signed()
}
