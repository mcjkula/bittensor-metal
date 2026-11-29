//! Widening casts that a `const fn` cannot write with `From`.

/// Widens a depth level to an index.
pub(crate) const fn widen_u8_to_usize(value: u8) -> usize {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and every u8 fits in usize"
    )]
    let wide = value as usize;
    wide
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widen_u8_to_usize_keeps_every_value() {
        for value in [0, 1, 64, u8::MAX] {
            assert_eq!(widen_u8_to_usize(value), usize::from(value));
        }
    }
}
