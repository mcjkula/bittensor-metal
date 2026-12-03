//! Sizes and alignment of event carriers at both pointer widths.

use core::fmt::{self, Display, Formatter};

use crate::rust::RenderError;
use crate::rust::decode::variant::event::payload::Payload;

/// The width of a 32-bit pointer, in bytes.
const WORD32: u32 = 4;

/// The width of a 64-bit pointer, in bytes.
const WORD64: u32 = 8;

/// The bytes in the C cursor's length, pointer, extent, index and tag.
const CURSOR_WORDS: u32 = 5;

/// A C size, alignment, or offset computed for both pointer widths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Extent {
    pub bytes32: u32,
    pub bytes64: u32,
}

impl Extent {
    /// Zero bytes on both pointer widths.
    pub(crate) const ZERO: Self = Self::same(0);
    /// One byte on both pointer widths.
    pub(crate) const ONE: Self = Self::same(1);
    /// The alignment of `size_t` or a pointer.
    pub(crate) const WORD: Self = Self { bytes32: WORD32, bytes64: WORD64 };
    /// The C cursor representation.
    pub(crate) const CURSOR: Self =
        Self { bytes32: CURSOR_WORDS * WORD32, bytes64: CURSOR_WORDS * WORD64 };

    /// The C slice representation.
    pub(crate) const SLICE: Self = Self { bytes32: 2 * WORD32, bytes64: 2 * WORD64 };

    /// An extent independent of pointer width.
    pub(crate) const fn same(bytes: u32) -> Self {
        Self { bytes32: bytes, bytes64: bytes }
    }

    /// Appends one extent to another.
    pub(crate) fn add(self, other: Self) -> Result<Self, RenderError> {
        Ok(Self {
            bytes32: self.bytes32.checked_add(other.bytes32).ok_or(RenderError::SizeOverflow)?,
            bytes64: self.bytes64.checked_add(other.bytes64).ok_or(RenderError::SizeOverflow)?,
        })
    }

    /// Rounds each size or offset to the next aligned location.
    pub(crate) fn round(self, align: Self) -> Result<Self, RenderError> {
        Ok(Self {
            bytes32: self
                .bytes32
                .checked_next_multiple_of(align.bytes32)
                .ok_or(RenderError::SizeOverflow)?,
            bytes64: self
                .bytes64
                .checked_next_multiple_of(align.bytes64)
                .ok_or(RenderError::SizeOverflow)?,
        })
    }

    /// Reports whether the extent is aligned on both targets.
    pub(crate) fn is_aligned(self, align: Self) -> bool {
        self.bytes32.is_multiple_of(align.bytes32) && self.bytes64.is_multiple_of(align.bytes64)
    }

    /// Takes the larger extent for each target.
    pub(crate) fn max(self, other: Self) -> Self {
        Self { bytes32: self.bytes32.max(other.bytes32), bytes64: self.bytes64.max(other.bytes64) }
    }

    /// Reports whether this extent is zero on both targets.
    pub(crate) const fn is_zero(self) -> bool {
        self.bytes32 == 0 && self.bytes64 == 0
    }

    /// Sizes an array of same-sized carriers.
    pub(crate) fn repeat(self, count: u32) -> Result<Self, RenderError> {
        Ok(Self {
            bytes32: self.bytes32.checked_mul(count).ok_or(RenderError::SizeOverflow)?,
            bytes64: self.bytes64.checked_mul(count).ok_or(RenderError::SizeOverflow)?,
        })
    }

    /// Returns the space between two extents.
    pub(crate) fn subtract(self, other: Self) -> Result<Self, RenderError> {
        Ok(Self {
            bytes32: self.bytes32.checked_sub(other.bytes32).ok_or(RenderError::Malformed)?,
            bytes64: self.bytes64.checked_sub(other.bytes64).ok_or(RenderError::Malformed)?,
        })
    }
}

impl Display for Extent {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self { bytes32, bytes64 } = *self;
        if bytes32 == bytes64 {
            write!(f, "{bytes32}")
        } else {
            write!(f, "if size_of::<usize>() == {WORD32} {{ {bytes32} }} else {{ {bytes64} }}")
        }
    }
}

/// Returns the union's rounded size and maximum alignment on both targets.
pub(crate) fn union_extent(payloads: &[Option<Payload>]) -> Result<(Extent, Extent), RenderError> {
    let mut size = Extent::ZERO;
    let mut align = Extent::ONE;
    for payload in payloads.iter().flatten() {
        size = size.max(payload.size);
        align = align.max(payload.align);
    }
    Ok((size.round(align)?, align))
}
