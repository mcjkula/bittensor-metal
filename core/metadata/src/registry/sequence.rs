//! Counted sequences read in place: a compact count, then that many records.
//!
//! A sequence is decoded once, which checks every record and fixes its extent; iterating it
//! later reads each record again from the borrowed bytes.

use core::fmt;
use core::marker::PhantomData;

use crate::cast;
use crate::registry::wire::{self, ViewError};

/// A record of a counted sequence.
pub trait Element<'bytes>: Sized {
    /// What decoding a record needs besides its bytes, such as the number of types.
    type Context: Copy + fmt::Debug + Eq;
    /// Reasons a record is rejected.
    type Error: Copy;
    /// The error of a malformed count.
    const MALFORMED: Self::Error;

    /// Decodes one record from the front of `input`, and returns it with the rest.
    ///
    /// # Errors
    ///
    /// The reason the record is rejected.
    fn decode(
        input: &'bytes [u8],
        context: Self::Context,
    ) -> Result<(Self, &'bytes [u8]), Self::Error>;
}

/// A decoded counted sequence: its count and the exact bytes of its records.
pub struct Counted<'bytes, T: Element<'bytes>> {
    /// Number of records.
    count: u32,
    /// The records, without the count.
    bytes: &'bytes [u8],
    /// What decoding a record needs.
    context: T::Context,
    /// The record type.
    element: PhantomData<fn() -> T>,
}

impl<'bytes, T: Element<'bytes>> Counted<'bytes, T> {
    /// A sequence of `count` records that `bytes` holds exactly.
    pub(crate) const fn from_parts(count: u32, bytes: &'bytes [u8], context: T::Context) -> Self {
        Self { count, bytes, context, element: PhantomData }
    }

    /// Decodes a counted sequence from the front of `input`, checking every record, and returns
    /// it with the rest.
    ///
    /// # Errors
    ///
    /// The error of a malformed count, or of the first rejected record.
    pub(crate) fn decode(
        input: &'bytes [u8],
        context: T::Context,
    ) -> Result<(Self, &'bytes [u8]), T::Error> {
        let Ok((count, start)) = decode_header(input) else { return Err(T::MALFORMED) };
        let mut rest = start;
        for _ in 0..count {
            (_, rest) = T::decode(rest, context)?;
        }
        let Some(bytes) = slice_prefix(start, rest) else { return Err(T::MALFORMED) };
        Ok((Self::from_parts(count, bytes, context), rest))
    }

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    /// Returns the number of records.
    #[must_use]
    pub const fn len(&self) -> u32 {
        self.count
    }

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    /// Returns whether the sequence has no record.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    /// Returns the bytes of the records.
    #[must_use]
    pub const fn bytes(&self) -> &'bytes [u8] {
        self.bytes
    }

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    /// Returns what decoding a record needs.
    #[must_use]
    pub const fn context(&self) -> T::Context {
        self.context
    }

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    /// Returns an iterator over the records.
    #[must_use]
    pub const fn iter(&self) -> CountedIter<'bytes, T> {
        CountedIter {
            remaining: self.count,
            bytes: self.bytes,
            context: self.context,
            element: PhantomData,
        }
    }
}

impl<'bytes, T: Element<'bytes>> Clone for Counted<'bytes, T> {
    // laws: unverified -- generic Element or output type parameter outside SMT subset
    fn clone(&self) -> Self {
        *self
    }
}

impl<'bytes, T: Element<'bytes>> Copy for Counted<'bytes, T> {}

impl<'bytes, T: Element<'bytes>> fmt::Debug for Counted<'bytes, T> {
    // laws: unverified -- generic Element or output type parameter outside SMT subset
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Counted")
            .field("count", &self.count)
            .field("bytes", &self.bytes)
            .field("context", &self.context)
            .finish()
    }
}

impl<'bytes, T: Element<'bytes>> PartialEq for Counted<'bytes, T> {
    // laws: unverified -- generic Element or output type parameter outside SMT subset
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count && self.bytes == other.bytes && self.context == other.context
    }
}

impl<'bytes, T: Element<'bytes>> Eq for Counted<'bytes, T> {}

impl<'bytes, T: Element<'bytes>> IntoIterator for &Counted<'bytes, T> {
    type Item = Result<T, ViewError>;
    type IntoIter = CountedIter<'bytes, T>;

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    fn into_iter(self) -> CountedIter<'bytes, T> {
        self.iter()
    }
}

/// Iterator over the records of a [`Counted`], returned by [`Counted::iter`].
///
/// A malformed record yields [`ViewError::Malformed`] and leaves the iterator where it was.
pub struct CountedIter<'bytes, T: Element<'bytes>> {
    /// Records not yet read.
    remaining: u32,
    /// Bytes of the records not yet read.
    bytes: &'bytes [u8],
    /// What decoding a record needs.
    context: T::Context,
    /// The record type.
    element: PhantomData<fn() -> T>,
}

impl<'bytes, T: Element<'bytes>> CountedIter<'bytes, T> {
    // laws: unverified -- generic Element or output type parameter outside SMT subset
    /// Returns the number of records not yet read.
    #[must_use]
    pub const fn remaining(&self) -> u32 {
        self.remaining
    }

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    /// Returns the bytes of the records not yet read.
    #[must_use]
    pub const fn bytes(&self) -> &'bytes [u8] {
        self.bytes
    }
}

impl<'bytes, T: Element<'bytes>> Iterator for CountedIter<'bytes, T> {
    type Item = Result<T, ViewError>;

    // laws: unverified -- generic Element or output type parameter outside SMT subset
    fn next(&mut self) -> Option<Self::Item> {
        let after = match check_next(self.remaining, self.bytes.len()) {
            Ok(Some(after)) => after,
            Ok(None) => return None,
            Err(failure) => return Some(Err(failure)),
        };
        let Ok((value, rest)) = T::decode(self.bytes, self.context) else {
            return Some(Err(ViewError::Malformed));
        };
        let rest = match finish_next(after, rest) {
            Ok(rest) => rest,
            Err(failure) => return Some(Err(failure)),
        };
        self.bytes = rest;
        self.remaining = after;
        Some(Ok(value))
    }
}

/// Decodes the compact length header of a counted sequence out of line.
// reason: shares 1 compact-length decoder across 10+ `Counted<T>::decode` instantiations.
#[inline(never)]
fn decode_header(input: &[u8]) -> Result<(u32, &[u8]), ViewError> {
    wire::length(input)
}

/// Returns the consumed byte prefix of `start` before `rest` out of line.
// reason: shares 1 prefix slicer across 10+ `Counted<T>::decode` instantiations.
#[inline(never)]
fn slice_prefix<'bytes>(start: &'bytes [u8], rest: &'bytes [u8]) -> Option<&'bytes [u8]> {
    start.get(..wire::consumed(start, rest))
}

/// Validates iterator bounds and returns the decremented remaining count, or `None` when complete.
// reason: shares 1 bounds checker across 10+ `CountedIter<T>::next` instantiations.
#[inline(never)]
fn check_next(remaining: u32, byte_len: usize) -> Result<Option<u32>, ViewError> {
    if cast::widen_u32_to_usize(remaining) > byte_len {
        return Err(ViewError::Malformed);
    }
    let Some(after) = remaining.checked_sub(1) else {
        return if byte_len == 0 { Ok(None) } else { Err(ViewError::Malformed) };
    };
    Ok(Some(after))
}

/// Rejects trailing bytes once the final element of a counted sequence has been decoded and
/// returns the validated remaining slice.
// reason: shares 1 terminal slice check across 10+ `CountedIter<T>::next` instantiations.
#[inline(never)]
fn finish_next(after: u32, rest: &[u8]) -> Result<&[u8], ViewError> {
    if after == 0 && !rest.is_empty() {
        return Err(ViewError::Malformed);
    }
    Ok(rest)
}

impl<'bytes, T: Element<'bytes>> Clone for CountedIter<'bytes, T> {
    // laws: unverified -- generic Element or output type parameter outside SMT subset
    fn clone(&self) -> Self {
        Self {
            remaining: self.remaining,
            bytes: self.bytes,
            context: self.context,
            element: PhantomData,
        }
    }
}

impl<'bytes, T: Element<'bytes>> fmt::Debug for CountedIter<'bytes, T> {
    // laws: unverified -- generic Element or output type parameter outside SMT subset
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CountedIter")
            .field("remaining", &self.remaining)
            .field("bytes", &self.bytes)
            .field("context", &self.context)
            .finish()
    }
}
