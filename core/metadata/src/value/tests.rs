//! A registry of definitions given in a table, for tests of the walks and cursors.

use crate::decode::QueryError;
use crate::registry::path::Path;
use crate::registry::{PortableType, TypeDef, TypeId};
use crate::value::Resolver;

/// Definitions by type id, over the bytes that wire children name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Table<'bytes> {
    /// The definition of each type id.
    pub definitions: &'bytes [TypeDef<'bytes>],
    /// The bytes cursors name wire children in.
    pub base: &'bytes [u8],
    /// The type count wire fields are read with, if the table reports one.
    pub count: Option<u32>,
    /// The one type with a path, and its path.
    pub path: Option<(TypeId, Path<'bytes>)>,
}

impl<'bytes> Table<'bytes> {
    /// A table of `definitions` with no wire bytes.
    pub(crate) const fn new(definitions: &'bytes [TypeDef<'bytes>]) -> Self {
        Self { definitions, base: &[], count: None, path: None }
    }
}

impl<'bytes> Resolver<'bytes> for Table<'bytes> {
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        let type_def = self.type_def(id)?;
        let path = match self.path {
            Some((path_id, named)) if path_id == id => named,
            Some(_) | None => Path::from_parts(0, &[], ()),
        };
        Ok(PortableType { type_id: id, path, type_def })
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        self.definitions.get(id.index()).copied().ok_or(QueryError::UnknownType)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        self.base
    }

    fn type_bound(&self) -> Option<u32> {
        self.count
    }
}
