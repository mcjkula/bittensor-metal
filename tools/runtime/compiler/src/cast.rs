//! Integer conversions that the type system calls lossy but the bounds make exact.

const _: () = assert!(usize::BITS >= u32::BITS, "type ids and counts are 32 bits wide");

/// Widens a 32-bit count or type id to an index.
pub(crate) const fn widen_u32_to_usize(value: u32) -> usize {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at least 32 bits wide, asserted above"
    )]
    let wide = value as usize;
    wide
}
