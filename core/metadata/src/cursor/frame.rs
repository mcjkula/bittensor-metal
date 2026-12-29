//! The frames a value cursor keeps open: integer state that names each aggregate's children by
//! wire index and offset.

use crate::cast;
use crate::cursor::CursorError;
use crate::registry::field::Fields;
use crate::registry::{TypeId, TypeIds};
use crate::value::IndexedChildren;

/// Wire index of [`ChildKind::WireFields`].
pub(crate) const WIRE_FIELDS: u8 = 0;

/// Wire index of [`ChildKind::ProofFields`].
pub(crate) const PROOF_FIELDS: u8 = 1;

/// Wire index of [`ChildKind::WireTypeIds`].
pub(crate) const WIRE_TYPE_IDS: u8 = 2;

/// Wire index of [`ChildKind::ProofTypeIds`].
pub(crate) const PROOF_TYPE_IDS: u8 = 3;

/// Wire index of [`ChildKind::Repeated`].
pub(crate) const REPEATED: u8 = 4;

/// Wire index of [`ChildKind::IndexedFields`].
pub(crate) const INDEXED_FIELDS: u8 = 5;

/// Wire index of [`ChildKind::IndexedTypeIds`].
pub(crate) const INDEXED_TYPE_IDS: u8 = 6;

/// The wire index of each child kind.
const CHILD_KINDS: [(u8, ChildKind); 7] = [
    (WIRE_FIELDS, ChildKind::WireFields),
    (PROOF_FIELDS, ChildKind::ProofFields),
    (WIRE_TYPE_IDS, ChildKind::WireTypeIds),
    (PROOF_TYPE_IDS, ChildKind::ProofTypeIds),
    (REPEATED, ChildKind::Repeated),
    (INDEXED_FIELDS, ChildKind::IndexedFields),
    (INDEXED_TYPE_IDS, ChildKind::IndexedTypeIds),
];

/// How a frame names its children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChildKind {
    /// Wire fields of a composite or variant, located by byte offset and length.
    WireFields,
    /// Fields of an RFC-0078 proof, located by byte offset and length.
    ProofFields,
    /// Wire type ids of a tuple, located by byte offset and length.
    WireTypeIds,
    /// Type references of an RFC-0078 proof tuple, located by byte offset and length.
    ProofTypeIds,
    /// One element type, repeated.
    Repeated,
    /// Indexed composite fields, by first index and count.
    IndexedFields,
    /// Indexed tuple items, by first index and count.
    IndexedTypeIds,
}

/// The children of one aggregate still to visit, in two 32-bit words; its kind is kept beside
/// it, three bits per frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub(crate) struct Frame {
    /// The byte offset, first index or element type of the next child.
    pub child_offset: u32,
    /// Bytes or children still to visit.
    pub remaining: u32,
}

const _: () =
    assert!(size_of::<Frame>() == 8 && align_of::<Frame>() == 4, "a frame is two 32-bit words");

impl Frame {
    /// A frame with no children.
    pub(crate) const EMPTY: Self = Self { child_offset: 0, remaining: 0 };

    /// The frame of `remaining` children from `child_offset`.
    pub(crate) fn try_new(child_offset: usize, remaining: usize) -> Result<Self, CursorError> {
        let (Ok(child_offset), Ok(remaining)) =
            (u32::try_from(child_offset), u32::try_from(remaining))
        else {
            return Err(CursorError::Malformed);
        };
        Ok(Self { child_offset, remaining })
    }

    /// Moves past the bytes of a child, of which `after` remain.
    pub(crate) fn advance(&mut self, after: usize) -> Result<(), CursorError> {
        let Ok(after) = u32::try_from(after) else { return Err(CursorError::Malformed) };
        let Some(consumed) = self.remaining.checked_sub(after) else {
            return Err(CursorError::Malformed);
        };
        if consumed == 0 {
            return Err(CursorError::Malformed);
        }
        let Some(offset) = self.child_offset.checked_add(consumed) else {
            return Err(CursorError::Malformed);
        };
        self.child_offset = offset;
        self.remaining = after;
        Ok(())
    }

    /// Checks the frame's own bounds.
    pub(crate) fn validate(self, kind: ChildKind) -> Result<(), CursorError> {
        let bounded = kind == ChildKind::Repeated
            || cast::widen_u32_to_usize(self.child_offset)
                .checked_add(cast::widen_u32_to_usize(self.remaining))
                .is_some();
        if !bounded {
            return Err(CursorError::InvalidCursor);
        }
        Ok(())
    }

    /// Returns the bytes the frame has left to visit in `base`.
    pub(crate) fn bytes(self, base: &[u8]) -> Option<&[u8]> {
        base.get(cast::widen_u32_to_usize(self.child_offset)..)?
            .get(..cast::widen_u32_to_usize(self.remaining))
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// The children an aggregate opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Children<'bytes> {
    /// Wire fields.
    Fields(Fields<'bytes>),
    /// Wire type ids.
    TypeIds(TypeIds<'bytes>),
    /// Indexed composite fields.
    IndexedFields(IndexedChildren),
    /// Indexed tuple items.
    IndexedTypeIds(IndexedChildren),
    /// One element type, repeated `count` times.
    Repeated {
        /// The element type.
        ty: TypeId,
        /// Number of elements.
        count: usize,
    },
}

impl Children<'_> {
    /// Returns the number of children.
    pub(crate) const fn count(&self) -> usize {
        match *self {
            Self::Fields(fields) => cast::widen_u32_to_usize(fields.len()),
            Self::TypeIds(items) => cast::widen_u32_to_usize(items.len()),
            Self::IndexedFields(run) | Self::IndexedTypeIds(run) => {
                cast::widen_u32_to_usize(run.count)
            }
            Self::Repeated { ty: _, count } => count,
        }
    }
}

/// Returns how a frame names its children, from the kind's wire index.
pub(crate) fn child_kind(wire: u8) -> Result<ChildKind, CursorError> {
    for (index, kind) in CHILD_KINDS {
        if index == wire {
            return Ok(kind);
        }
    }
    Err(CursorError::InvalidCursor)
}
