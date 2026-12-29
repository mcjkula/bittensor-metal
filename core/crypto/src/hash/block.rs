//! Input that waits until it fills a block of a hash, and the words of a block.

use core::fmt;

use zeroize::Zeroize;

use crate::wipe;

/// The byte SHA-2 appends to a message: one set bit, then zeros.
const SHA2_MARKER: u8 = 0x80;

/// Words of a block of `BLAKE2b` and BLAKE3, and of the SHA-2 schedule ring.
pub(crate) const WRAPPED_WORDS: usize = 16;

/// Keeps a position inside [`WRAPPED_WORDS`] words.
const WRAPPED_MASK: usize = WRAPPED_WORDS - 1;

/// The input bytes of a hash that do not yet fill a block.
pub(crate) struct Pending<const BLOCK: usize> {
    /// The block being filled; the bytes past `len` hold no input.
    bytes: [u8; BLOCK],
    /// Number of input bytes at the front of `bytes`, at most `BLOCK`.
    len: usize,
}

impl<const BLOCK: usize> Pending<BLOCK> {
    /// No input.
    pub(crate) const EMPTY: Self = {
        assert!(BLOCK > 0, "a block holds at least one byte");
        Self { bytes: [0; BLOCK], len: 0 }
    };

    /// The pending input.
    pub(crate) fn input(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or(&self.bytes)
    }

    /// Copies `source` into this block, in place.
    pub(crate) const fn assign(&mut self, source: &Self) {
        self.bytes = source.bytes;
        self.len = source.len;
    }

    /// Exposes the backing buffer and current byte count for rate-independent absorption.
    pub(crate) const fn parts_mut(&mut self) -> (&mut [u8; BLOCK], &mut usize) {
        (&mut self.bytes, &mut self.len)
    }

    /// Takes `input`: completes the pending block, passes it and every whole block of `input`
    /// to `compress`, and keeps the rest, which is shorter than a block.
    pub(crate) fn absorb<F: FnMut(&[u8; BLOCK])>(&mut self, input: &[u8], mut compress: F) {
        let mut rest = input;
        if self.len != 0 {
            rest = self.fill(rest);
            if self.len != BLOCK {
                return;
            }
            compress(&self.bytes);
            self.len = 0;
        }
        let (blocks, tail) = rest.as_chunks::<BLOCK>();
        for block in blocks {
            compress(block);
        }
        self.keep(tail);
    }

    /// Takes `input` as [`Pending::absorb`] does, except that a whole block is compressed only
    /// once more input follows it, so the last block of a message is still pending when it ends.
    pub(crate) fn absorb_holding_last<F: FnMut(&[u8; BLOCK])>(
        &mut self,
        input: &[u8],
        mut compress: F,
    ) {
        let mut rest = input;
        if self.len != 0 {
            let free = self.bytes.iter().skip(self.len).len();
            if rest.len() <= free {
                let _: &[u8] = self.fill(rest);
                return;
            }
            rest = self.fill(rest);
            compress(&self.bytes);
            self.len = 0;
        }
        let (compressed, kept) = split_last(rest);
        for block in compressed {
            compress(block);
        }
        self.keep(kept);
    }

    /// Ends the message as SHA-2 does: appends the marker bit and zeros, compressing one more
    /// block when the length field no longer fits, and writes `length` into the end of the last
    /// block, which goes to `compress`. The pending input is gone afterwards.
    pub(crate) fn pad_with_length<const FIELD: usize, F: FnMut(&[u8; BLOCK])>(
        &mut self,
        length: [u8; FIELD],
        mut compress: F,
    ) {
        const { assert!(FIELD < BLOCK, "the length field leaves room for the marker") };
        let mut free = self.bytes.iter_mut().skip(self.len);
        if let Some(marker) = free.next() {
            *marker = SHA2_MARKER;
        }
        let room = free.len();
        for byte in free {
            *byte = 0;
        }
        if room < FIELD {
            compress(&self.bytes);
            self.bytes = [0; BLOCK];
        }
        // reason: `length` is shorter than the block (asserted above), so it bounds the copy and
        // lands in the last `FIELD` bytes.
        for (slot, byte) in self.bytes.iter_mut().rev().zip(length.iter().rev()) {
            *slot = *byte;
        }
        compress(&self.bytes);
        self.len = 0;
    }

    /// The block with the pending input in front and zeros after it.
    pub(crate) fn zero_padded(&mut self) -> &[u8; BLOCK] {
        for byte in self.bytes.iter_mut().skip(self.len) {
            *byte = 0;
        }
        &self.bytes
    }

    /// Copies the front of `input` into the free part of the block, and returns the rest.
    fn fill<'input>(&mut self, input: &'input [u8]) -> &'input [u8] {
        let free = self.bytes.iter_mut().skip(self.len);
        let (head, rest) = input.split_at_checked(free.len()).unwrap_or((input, &[]));
        // reason: `head` is at most as long as `free`, so the copy takes all of it.
        for (slot, byte) in free.zip(head) {
            *slot = *byte;
        }
        self.len = self.len.checked_add(head.len()).unwrap_or(BLOCK);
        rest
    }

    /// Makes `tail`, at most one block, the pending input.
    fn keep(&mut self, tail: &[u8]) {
        // reason: `tail` is at most one block, so the copy takes all of it.
        for (slot, byte) in self.bytes.iter_mut().zip(tail) {
            *slot = *byte;
        }
        self.len = tail.len();
    }
}

impl<const BLOCK: usize> Zeroize for Pending<BLOCK> {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
        self.len.zeroize();
    }
}

impl<const BLOCK: usize> fmt::Debug for Pending<BLOCK> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Pending(<redacted>)")
    }
}

/// Splits `input` into whole blocks and a last block, which is shorter than a block or, when
/// `input` is whole blocks, the last of them; it is empty only when `input` is.
pub(crate) fn split_last<const BLOCK: usize>(input: &[u8]) -> (&[[u8; BLOCK]], &[u8]) {
    let (blocks, tail) = input.as_chunks::<BLOCK>();
    match blocks.split_last() {
        Some((last, earlier)) if tail.is_empty() => (earlier, last.as_slice()),
        Some(_) | None => (blocks, tail),
    }
}

/// The word at `position` of `words`, taken modulo [`WRAPPED_WORDS`].
pub(crate) fn wrapped<T: Copy>(words: &[T; WRAPPED_WORDS], position: usize) -> T {
    let [first, ..] = words;
    *words.get(position & WRAPPED_MASK).unwrap_or(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeroize_wipes_the_whole_block() {
        let mut pending = Pending::<8>::EMPTY;
        let mut compressed = [0; 8];
        pending.absorb(&[0xA5; 13], |block| compressed = *block);
        assert_eq!(compressed, [0xA5; 8]);
        assert_eq!(pending.input(), [0xA5; 5]);
        pending.zeroize();
        assert_eq!(pending.bytes, [0; 8]);
        assert_eq!(pending.len, 0);
    }

    #[test]
    fn the_last_whole_block_waits_for_more_input() {
        let mut pending = Pending::<4>::EMPTY;
        let mut compressed = [0; 4];
        pending.absorb_holding_last(&[1, 1, 1, 1, 2, 2, 2, 2], |block| compressed = *block);
        assert_eq!(compressed, [1; 4]);
        assert_eq!(pending.input(), [2; 4]);
        pending.absorb_holding_last(&[3], |block| compressed = *block);
        assert_eq!(compressed, [2; 4]);
        assert_eq!(pending.input(), [3]);
    }
}
