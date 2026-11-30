//! The exact split of a byte array into two arrays.

/// Returns the first `HEAD` and the last `TAIL` bytes of `bytes`, which has `HEAD + TAIL`.
///
/// The standard library splits an array only through a checked slice split. The assertion makes
/// that split exact, so the zero arrays of the other arm are never returned.
pub(crate) fn split<const HEAD: usize, const TAIL: usize, const BYTES: usize>(
    bytes: &[u8; BYTES],
) -> (&[u8; HEAD], &[u8; TAIL]) {
    const { assert!(HEAD + TAIL == BYTES, "the two parts cover the array") };
    if let Some((head, tail)) = bytes.split_first_chunk::<HEAD>()
        && let Some(tail) = tail.as_array::<TAIL>()
    {
        return (head, tail);
    }
    (const { &[0; HEAD] }, const { &[0; TAIL] })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_returns_both_parts() {
        let bytes = [1_u8, 2, 3, 4, 5];
        let (head, tail) = split::<2, 3, 5>(&bytes);
        assert_eq!((head, tail), (&[1, 2], &[3, 4, 5]));
    }

    #[test]
    fn split_returns_an_empty_part_at_either_end() {
        let bytes = [7_u8, 8];
        assert_eq!(split::<0, 2, 2>(&bytes), (&[], &[7, 8]));
        assert_eq!(split::<2, 0, 2>(&bytes), (&[7, 8], &[]));
    }
}
