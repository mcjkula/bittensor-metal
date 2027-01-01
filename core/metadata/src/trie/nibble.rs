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
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether there is no nibble.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the bytes that hold the nibbles.
    #[must_use]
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

    /// Returns whether the nibbles of `self` starting at `offset` begin with `partial`, using a
    /// byte-slice comparison when `offset` and `partial` share nibble parity.
    // reason: stack-frame barrier keeping `matches_aligned` separate from `proof_nodes_dyn` while
    // `lookup_from` hashes proof nodes on Cortex-M33.
    #[inline(never)]
    pub(crate) fn matches_at(&self, offset: usize, partial: &Self) -> Result<bool, TrieError> {
        let Some(rest) = self.len.checked_sub(offset) else { return Ok(false) };
        if partial.len > rest {
            return Ok(false);
        }
        if partial.len == 0 {
            return Ok(true);
        }
        let self_phys = offset.checked_add(usize::from(self.odd)).ok_or(TrieError::Malformed)?;
        let self_odd = self_phys % NIBBLES_PER_BYTE == 1;
        if self_odd == partial.odd {
            return self.matches_aligned(self_phys / NIBBLES_PER_BYTE, partial);
        }
        for index in 0..partial.len {
            let at = offset.checked_add(index).ok_or(TrieError::Malformed)?;
            if self.at(at)? != partial.at(index)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Byte-aligned fast path for [`Self::matches_at`].
    fn matches_aligned(&self, mut self_byte: usize, partial: &Self) -> Result<bool, TrieError> {
        let mut part_byte: usize = 0;
        let mut remaining = partial.len;
        if partial.odd {
            let &sb = self.bytes.get(self_byte).ok_or(TrieError::Malformed)?;
            let &pb = partial.bytes.first().ok_or(TrieError::Malformed)?;
            if (sb & LOW_NIBBLE) != (pb & LOW_NIBBLE) {
                return Ok(false);
            }
            self_byte = self_byte.checked_add(1).ok_or(TrieError::Malformed)?;
            part_byte = 1;
            remaining = remaining.saturating_sub(1);
        }
        let whole_bytes = remaining / NIBBLES_PER_BYTE;
        if whole_bytes != 0 {
            let self_end = self_byte.checked_add(whole_bytes).ok_or(TrieError::Malformed)?;
            let part_end = part_byte.checked_add(whole_bytes).ok_or(TrieError::Malformed)?;
            let self_slice = self.bytes.get(self_byte..self_end).ok_or(TrieError::Malformed)?;
            let part_slice = partial.bytes.get(part_byte..part_end).ok_or(TrieError::Malformed)?;
            if self_slice != part_slice {
                return Ok(false);
            }
            self_byte = self_end;
            part_byte = part_end;
        }
        if remaining % NIBBLES_PER_BYTE == 1 {
            let &sb = self.bytes.get(self_byte).ok_or(TrieError::Malformed)?;
            let &pb = partial.bytes.get(part_byte).ok_or(TrieError::Malformed)?;
            if (sb >> NIBBLE_BITS) != (pb >> NIBBLE_BITS) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Returns the bytes `nibble_count` nibbles occupy.
pub(crate) const fn byte_count(nibble_count: usize) -> usize {
    nibble_count.div_ceil(NIBBLES_PER_BYTE)
}

/// A storage key presented as nibbles of one slice or a concatenated `(prefix, suffix)` pair
/// without copying or allocating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeyNibbles<'bytes> {
    /// Optional leading byte slice (for example `:child_storage:default:`).
    prefix: &'bytes [u8],
    /// Trailing key bytes.
    suffix: &'bytes [u8],
    /// Total number of nibbles (`2 * (prefix.len() + suffix.len())`).
    len: usize,
}

impl<'bytes> KeyNibbles<'bytes> {
    /// Returns the nibbles of a single storage key slice.
    pub(crate) fn of_key(key: &'bytes [u8]) -> Result<Self, TrieError> {
        let len = key.len().checked_mul(NIBBLES_PER_BYTE).ok_or(TrieError::Overflow)?;
        Ok(Self { prefix: &[], suffix: key, len })
    }

    /// Returns the nibbles of `prefix || suffix` without allocating.
    pub(crate) fn of_prefixed(
        prefix: &'bytes [u8],
        suffix: &'bytes [u8],
    ) -> Result<Self, TrieError> {
        let bytes = prefix.len().checked_add(suffix.len()).ok_or(TrieError::Overflow)?;
        let len = bytes.checked_mul(NIBBLES_PER_BYTE).ok_or(TrieError::Overflow)?;
        Ok(Self { prefix, suffix, len })
    }

    /// Returns the total number of nibbles.
    pub(crate) const fn len(&self) -> usize {
        self.len
    }

    /// Returns the nibble at `index`.
    pub(crate) fn at(&self, index: usize) -> Result<u8, TrieError> {
        if index >= self.len {
            return Err(TrieError::Malformed);
        }
        let byte_index = index / NIBBLES_PER_BYTE;
        let byte = match self.prefix.get(byte_index) {
            Some(&value) => value,
            None => {
                let tail_index =
                    byte_index.checked_sub(self.prefix.len()).ok_or(TrieError::Malformed)?;
                *self.suffix.get(tail_index).ok_or(TrieError::Malformed)?
            }
        };
        Ok(if index.is_multiple_of(NIBBLES_PER_BYTE) {
            byte >> NIBBLE_BITS
        } else {
            byte & LOW_NIBBLE
        })
    }

    /// Returns whether `self` starting at `offset` begins with `partial`, delegating to
    /// [`Nibbles::matches_at`] whenever `partial` falls within one segment.
    pub(crate) fn matches_at(
        &self,
        offset: usize,
        partial: &Nibbles<'_>,
    ) -> Result<bool, TrieError> {
        let Some(rest) = self.len.checked_sub(offset) else { return Ok(false) };
        if partial.len > rest {
            return Ok(false);
        }
        if partial.len == 0 {
            return Ok(true);
        }
        let prefix_nibbles = self.prefix.len().saturating_mul(NIBBLES_PER_BYTE);
        if self.prefix.is_empty() || offset >= prefix_nibbles {
            let tail = Nibbles::of_key(self.suffix)?;
            return tail.matches_at(offset.saturating_sub(prefix_nibbles), partial);
        }
        if let Some(end) = offset.checked_add(partial.len)
            && end <= prefix_nibbles
        {
            let head = Nibbles::of_key(self.prefix)?;
            return head.matches_at(offset, partial);
        }
        for index in 0..partial.len {
            let at = offset.checked_add(index).ok_or(TrieError::Malformed)?;
            if self.at(at)? != partial.at(index)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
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

    #[test]
    fn matches_at_agrees_across_aligned_and_misaligned_parities() {
        let key = Nibbles::of_key(&[0x12, 0xAB, 0xF0]).unwrap();
        let even = Nibbles::partial(&[0xAB, 0xF0], 4).unwrap();
        let odd = Nibbles::partial(&[0x02, 0xAB, 0xF0], 5).unwrap();
        let short_odd = Nibbles::partial(&[0x02, 0xAB], 3).unwrap();
        let misaligned = Nibbles::partial(&[0x2A, 0xBF], 4).unwrap();
        assert_eq!(key.matches_at(2, &even), Ok(true));
        assert_eq!(key.matches_at(0, &even), Ok(false));
        assert_eq!(key.matches_at(1, &odd), Ok(true));
        assert_eq!(key.matches_at(1, &short_odd), Ok(true));
        assert_eq!(key.matches_at(1, &misaligned), Ok(true));
        assert_eq!(key.matches_at(2, &misaligned), Ok(false));
        assert_eq!(key.matches_at(6, &even), Ok(false));
    }
}
