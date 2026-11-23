//! Trie nibbles: 4-bit key digits, high half first.
//!
//! `LayoutV1` records the nibble count of a partial key in the node header and packs an odd leading
//! nibble into the low half of the first byte, whose high half is then zero. This is not
//! Ethereum's hex-prefix encoding.

use crate::trie::TrieError;

/// Nibbles in a byte.
const NIBBLES_PER_BYTE: usize = 2;

/// Bits of a nibble.
const NIBBLE_BITS: u8 = 4;

/// Mask of the low nibble of a byte.
const LOW_NIBBLE: u8 = 0x0F;

/// A run of nibbles read in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nibbles<'bytes> {
    /// Bytes that hold the nibbles.
    bytes: &'bytes [u8],
    /// Whether the run starts at the low half of the first byte.
    odd: bool,
    /// Number of nibbles.
    len: usize,
}

impl<'bytes> Nibbles<'bytes> {
    /// Returns the nibbles of a storage key: two per byte.
    pub fn of_key(key: &'bytes [u8]) -> Result<Self, TrieError> {
        let len = key.len().checked_mul(NIBBLES_PER_BYTE).ok_or(TrieError::Overflow)?;
        Ok(Self { bytes: key, odd: false, len })
    }

    /// Returns the partial key of `nibble_count` nibbles that `encoded` holds.
    pub fn partial(encoded: &'bytes [u8], nibble_count: usize) -> Result<Self, TrieError> {
        if encoded.len() != byte_count(nibble_count) {
            return Err(TrieError::Malformed);
        }
        let odd = nibble_count % NIBBLES_PER_BYTE == 1;
        if odd && encoded.first().is_some_and(|&first| first & !LOW_NIBBLE != 0) {
            return Err(TrieError::Malformed);
        }
        Ok(Self { bytes: encoded, odd, len: nibble_count })
    }

    /// Returns the number of nibbles.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether there is no nibble.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the bytes that hold the nibbles.
    pub const fn bytes(&self) -> &'bytes [u8] {
        self.bytes
    }

    /// Returns the nibble at `index`.
    pub fn at(&self, index: usize) -> Result<u8, TrieError> {
        if index >= self.len {
            return Err(TrieError::Malformed);
        }
        let physical = index.checked_add(usize::from(self.odd)).ok_or(TrieError::Malformed)?;
        let &byte = self.bytes.get(physical / NIBBLES_PER_BYTE).ok_or(TrieError::Malformed)?;
        Ok(if physical % NIBBLES_PER_BYTE == 0 { byte >> NIBBLE_BITS } else { byte & LOW_NIBBLE })
    }
}

/// Returns the bytes `nibble_count` nibbles occupy.
pub(crate) const fn byte_count(nibble_count: usize) -> usize {
    nibble_count.div_ceil(NIBBLES_PER_BYTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digits(nibbles: &Nibbles<'_>) -> [u8; 6] {
        let mut output = [0_u8; 6];
        for (index, slot) in output.iter_mut().enumerate().take(nibbles.len()) {
            *slot = nibbles.at(index).unwrap();
        }
        output
    }

    #[test]
    fn storage_keys_are_big_nibble_first_views() {
        let key = Nibbles::of_key(&[0x12, 0xAB, 0xF0]).unwrap();
        assert_eq!(key.len(), 6);
        assert_eq!(digits(&key), [1, 2, 10, 11, 15, 0]);
        assert_eq!(key.at(6), Err(TrieError::Malformed));
    }

    #[test]
    fn layout_v1_partial_keys_enforce_odd_nibble_padding() {
        let even = Nibbles::partial(&[0x12, 0xAB], 4).unwrap();
        assert_eq!(digits(&even), [1, 2, 10, 11, 0, 0]);
        let odd = Nibbles::partial(&[0x01, 0x23], 3).unwrap();
        assert_eq!(digits(&odd), [1, 2, 3, 0, 0, 0]);
        assert_eq!(Nibbles::partial(&[0x11, 0x23], 3), Err(TrieError::Malformed));
        assert_eq!(Nibbles::partial(&[0x01], 3), Err(TrieError::Malformed));
    }
}
