//! The types of a model and the position of each metadata type id among them.

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::registry::{PortableType, TypeDef, TypeId};
use bittensor_metadata::value::Resolver;

use crate::cast;
use crate::model::Type;

/// The types of a model with the map from metadata type ids to their indices.
#[derive(Debug, Clone, Copy)]
pub struct Table<'model, 'metadata> {
    /// The types, in model order.
    pub types: &'model [Type<'metadata>],
    /// The model index of each metadata type id, or `None` when the model does not hold it.
    pub position: &'model [Option<u32>],
}

impl<'model, 'metadata> Table<'model, 'metadata> {
    /// Returns the model index of `id`.
    pub fn index(&self, id: TypeId) -> Option<u32> {
        let Some(Some(index)) = self.position.get(cast::widen_u32_to_usize(id.get())).copied()
        else {
            return None;
        };
        if cast::widen_u32_to_usize(index) >= self.types.len() {
            return None;
        }
        Some(index)
    }

    /// Returns the type `id`.
    pub fn get(&self, id: TypeId) -> Option<&'model Type<'metadata>> {
        self.types.get(cast::widen_u32_to_usize(self.index(id)?))
    }
}

/// The model's types are the registry its constants, custom values and signed encoding are read
/// against, as the generated code reads them.
impl<'metadata> Resolver<'metadata> for Table<'_, 'metadata> {
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'metadata>, QueryError> {
        self.get(id).map(|ty| ty.source).ok_or(QueryError::UnknownType)
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'metadata>, QueryError> {
        self.portable_type(id).map(|ty| ty.type_def)
    }

    fn cursor_base(&self) -> &'metadata [u8] {
        &[]
    }
}
