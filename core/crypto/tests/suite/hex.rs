//! Hex text of the vectors written in the tests.

use core::str;

/// The bytes of the hex text `text`.
pub(crate) fn bytes(text: &str) -> Vec<u8> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    assert!(rest.is_empty(), "hex text holds whole bytes");
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).expect("ASCII"), 16).expect("hex"))
        .collect()
}

/// The bytes of the hex text `text`, which holds exactly `N` of them.
pub(crate) fn array<const N: usize>(text: &str) -> [u8; N] {
    <[u8; N]>::try_from(bytes(text)).expect("the hex text holds the length")
}
