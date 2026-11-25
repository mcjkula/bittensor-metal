//! EVM transactions, RLP, H160 addresses and account association.

#![no_std]
#![forbid(unsafe_code)]

pub mod access_list;
pub mod association;
pub mod h160;
pub mod rlp;
mod signature;
pub mod transaction;
mod writer;

#[cfg(test)]
mod tests {
    use core::str;

    /// The `N` bytes of the hex text `text`.
    pub(crate) fn hex<const N: usize>(text: &str) -> [u8; N] {
        let mut bytes = [0_u8; N];
        let (pairs, odd) = text.as_bytes().as_chunks::<2>();
        assert_eq!((pairs.len(), odd.len()), (N, 0), "the text holds N bytes");
        // reason: the length of the text is asserted to be two digits per byte.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }
}
