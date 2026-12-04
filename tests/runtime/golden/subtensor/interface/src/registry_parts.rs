//! The const assembly of contiguous metadata registry arrays.

/// Assembles a contiguous static array in source order.
pub(crate) const fn join<T: Copy, const LEN: usize>(first: T, mut parts: &[&[T]]) -> [T; LEN] {
    let mut array = [first; LEN];
    let mut output = array.as_mut_slice();
    let mut copied: usize = 0;
    // Bound: each pass consumes one slice from `parts` until none remain.
    while let Some((&part, remaining_parts)) = parts.split_first() {
        let mut remaining = part;
        // Bound: each pass consumes one element from `remaining` until it is empty.
        while let Some((&value, tail)) = remaining.split_first() {
            copied = copied.saturating_add(1);
            if let [slot, rest @ ..] = output {
                *slot = value;
                output = rest;
            }
            remaining = tail;
        }
        parts = remaining_parts;
    }
    assert!(copied == LEN && output.is_empty(), "the fragments fill the generated array");
    array
}
