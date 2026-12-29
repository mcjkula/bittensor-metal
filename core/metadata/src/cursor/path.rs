//! A cursor over the segments of a type's path.

use crate::cursor::CursorError;
use crate::decode::QueryError;
use crate::registry::TypeId;
use crate::registry::path::Path;
use crate::value::Resolver;

/// A cursor over the path of one type: the type and the index of the next segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PathCursor {
    /// The type whose path is read.
    type_id: TypeId,
    /// Index of the next segment.
    index: u32,
}

impl PathCursor {
    /// Returns a cursor at the first segment of the path of `type_id`.
    #[must_use]
    pub const fn new(type_id: TypeId) -> Self {
        Self { type_id, index: 0 }
    }

    /// Returns a cursor at the segment `index` of the path of `type_id`, which [`Self::next`]
    /// checks against the path before it reads.
    #[must_use]
    pub const fn resume(type_id: TypeId, index: u32) -> Self {
        Self { type_id, index }
    }

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Returns the next segment from an already resolved `path`, or `None` after the last.
    pub fn next_in_path<'bytes>(
        &mut self,
        path: &Path<'bytes>,
    ) -> Result<Option<&'bytes [u8]>, CursorError> {
        if self.index > path.len() {
            return Err(CursorError::InvalidCursor);
        }
        let mut segments = path.iter();
        for _ in 0..self.index {
            if segments.next().is_some_and(|segment| segment.is_err()) {
                return Err(CursorError::Malformed);
            }
        }
        let Some(segment) = segments.next() else { return Ok(None) };
        let Ok(text) = segment else { return Err(CursorError::Malformed) };
        self.index = self.index.checked_add(1).ok_or(CursorError::Malformed)?;
        Ok(Some(text))
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the next segment, or `None` after the last, resolving the type's path in one call.
    pub fn next<'bytes, R: Resolver<'bytes> + ?Sized>(
        &mut self,
        resolver: &R,
    ) -> Result<Option<&'bytes [u8]>, CursorError> {
        if let Some(dynamic) = resolver.as_dyn() {
            return self.next_dyn(dynamic);
        }
        self.next_inner(resolver)
    }

    /// Returns the type whose path is read.
    #[must_use]
    pub const fn type_id(self) -> TypeId {
        self.type_id
    }

    /// Returns the index of the next segment.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.index
    }

    /// Shared non-generic path step over any [`Resolver`].
    // reason: collapses 3 per-resolver `PathCursor::next` copies into 1 symbol on Cortex-M33.
    #[inline(never)]
    fn next_dyn<'bytes>(
        &mut self,
        resolver: &dyn Resolver<'bytes>,
    ) -> Result<Option<&'bytes [u8]>, CursorError> {
        self.next_inner(resolver)
    }

    /// Resolves the type's path once and reads the next segment.
    fn next_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
        &mut self,
        resolver: &R,
    ) -> Result<Option<&'bytes [u8]>, CursorError> {
        let path = match resolver.type_path(self.type_id) {
            Ok(path) => path,
            Err(QueryError::Malformed) => return Err(CursorError::Malformed),
            Err(QueryError::UnknownType) => return Err(CursorError::UnknownType),
        };
        self.next_in_path(&path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{Primitive, TypeDef};
    use crate::value::tests::Table;

    #[test]
    fn path_cursor_returns_unknown_type_in_one_lookup_and_steps_through_segments() {
        let definitions = [TypeDef::Primitive(Primitive::U8)];
        let table = Table::new(&definitions);
        let mut missing = PathCursor::new(TypeId::new(9));
        assert_eq!(missing.next(&table), Err(CursorError::UnknownType));
        let path = Path::from_parts(2, b"\x0cfoo\x0cbar", ());
        let mut cursor = PathCursor::new(TypeId::new(0));
        assert_eq!(cursor.next_in_path(&path), Ok(Some(&b"foo"[..])));
        assert_eq!(cursor.next_in_path(&path), Ok(Some(&b"bar"[..])));
        assert_eq!(cursor.next_in_path(&path), Ok(None));
        let mut past = PathCursor::resume(TypeId::new(0), 3);
        assert_eq!(past.next_in_path(&path), Err(CursorError::InvalidCursor));
    }
}
