//! Zero-copy decoded sequence cursor and bit-sequence carrier.

use bittensor_metadata::depth::Depth;

use crate::error::DecodeError;

/// Decoder function pointer used by [`Cursor`] for one concrete wire element encoding.
pub(crate) type ElementDecode<'a, T> = fn(&'a [u8], Depth) -> Result<(T, &'a [u8]), DecodeError>;

/// Sentinel element decoder for empty default cursors (never called because `remaining == 0`).
fn empty_decode<'a, T>(_input: &'a [u8], _depth: Depth) -> Result<(T, &'a [u8]), DecodeError> {
    Err(DecodeError::Malformed)
}

/// Zero-copy iterator over a SCALE-encoded sequence or variable-size array.
pub struct Cursor<'a, T> {
    bytes: &'a [u8],
    remaining: usize,
    depth: Depth,
    decode: ElementDecode<'a, T>,
}

impl<'a, T> Cursor<'a, T> {
    /// Constructs a cursor over validated sequence element bytes.
    pub(crate) const fn new(
        bytes: &'a [u8],
        remaining: usize,
        depth: Depth,
        decode: ElementDecode<'a, T>,
    ) -> Self {
        Self { bytes, remaining, depth, decode }
    }

    /// Returns the number of unread elements remaining in this cursor.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.remaining
    }

    /// Returns whether no unread elements remain.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.remaining == 0
    }

    /// Returns the remaining unread SCALE element bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

impl<T> Clone for Cursor<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Cursor<'_, T> {}

impl<T> Default for Cursor<'_, T> {
    fn default() -> Self {
        Self { bytes: &[], remaining: 0, depth: Depth::ROOT, decode: empty_decode }
    }
}

impl<T> core::fmt::Debug for Cursor<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Cursor")
            .field("remaining", &self.remaining)
            .field("bytes_len", &self.bytes.len())
            .finish()
    }
}

impl<T> PartialEq for Cursor<'_, T> {
    fn eq(&self, other: &Self) -> bool {
        self.remaining == other.remaining
            && self.bytes == other.bytes
            && core::ptr::fn_addr_eq(self.decode, other.decode)
    }
}

impl<T> Eq for Cursor<'_, T> {}

impl<'a, T> Iterator for Cursor<'a, T> {
    type Item = Result<T, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        match (self.decode)(self.bytes, self.depth) {
            Ok((value, rest)) => {
                if self.remaining == 1 && !rest.is_empty() {
                    self.remaining = 0;
                    self.bytes = &[];
                    return Some(Err(DecodeError::TrailingBytes));
                }
                self.bytes = rest;
                self.remaining = self.remaining.saturating_sub(1);
                Some(Ok(value))
            }
            Err(error) => {
                self.remaining = 0;
                self.bytes = &[];
                Some(Err(error))
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

/// Borrowed SCALE bit sequence (`bit_len` logical bits packed into `bytes`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BitSequence<'a> {
    /// Logical bit count.
    pub bit_len: usize,
    /// Backing storage bytes in the metadata's bit-store and bit-order format.
    pub bytes: &'a [u8],
}
