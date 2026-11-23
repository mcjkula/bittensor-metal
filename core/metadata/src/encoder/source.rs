//! What an encoder writes and where the type of each next field comes from.

use crate::cast;
use crate::decode::encoding::{
    ByteSliceRef, CallEncoding, StorageKeyEncoding, ViewFunctionEncoding,
};
use crate::decode::open::MetadataView;
use crate::encoder::{self, EncodeError};
use crate::query::{self, KeyTypes};
use crate::registry::TypeId;

/// Bytes of the pallet and call indexes ahead of a call's arguments.
pub(crate) const CALL_PREFIX_BYTES: usize = 2;

/// What an encoder writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    /// One value of a type.
    Generic,
    /// The arguments of a call, after its pallet and call indexes.
    Call {
        /// Index of the pallet.
        pallet_index: u8,
        /// Index of the call.
        call_index: u8,
    },
    /// A storage key: the hashed prefix, then each hashed part.
    StorageKey {
        /// The pallet's storage prefix.
        prefix: ByteSliceRef,
        /// The entry's name.
        name: ByteSliceRef,
        /// One hasher index per part.
        hashers: ByteSliceRef,
    },
    /// The parameters of a runtime API method.
    ApiParams,
    /// The parameters of a view function, after its query id.
    ViewFunctionParams {
        /// The query id.
        query_id: ByteSliceRef,
    },
}

impl Target {
    /// The target of the arguments of `selected`.
    pub(crate) const fn call(selected: CallEncoding) -> Self {
        Self::Call { pallet_index: selected.pallet_index, call_index: selected.call_index }
    }

    /// The target of a key of `selected`.
    pub(crate) const fn storage_key(selected: &StorageKeyEncoding) -> Self {
        Self::StorageKey { prefix: selected.prefix, name: selected.name, hashers: selected.hashers }
    }

    /// The target of the parameters of `selected`.
    pub(crate) const fn view_function_params(selected: &ViewFunctionEncoding) -> Self {
        Self::ViewFunctionParams { query_id: selected.query_id }
    }

    /// Returns the bytes written before the first field.
    pub(crate) const fn prefix_len(&self) -> usize {
        match *self {
            Self::Call { pallet_index: _, call_index: _ } => CALL_PREFIX_BYTES,
            Self::ViewFunctionParams { query_id } => query_id.len,
            Self::Generic
            | Self::ApiParams
            | Self::StorageKey { prefix: _, name: _, hashers: _ } => 0,
        }
    }
}

/// The fields an encoder writes: what it writes, where their types come from and how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fields {
    /// What the encoder writes.
    pub target: Target,
    /// The types of the fields.
    pub source: TypeSource,
    /// Number of fields.
    pub count: u32,
}

/// Where the type of each next field is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SourceKind {
    /// No field is left.
    None,
    /// Wire fields, from a byte offset.
    Field,
    /// Runtime API or view function parameters, from a byte offset.
    Parameter,
    /// Wire type ids, from a byte offset.
    TypeId,
    /// One type, by id.
    Single,
}

/// The types of the fields still to encode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeSource {
    /// Where the types are read.
    pub kind: SourceKind,
    /// The byte offset of the next type, or the one type's id.
    pub value: usize,
    /// Types still to read.
    pub remaining: u32,
}

impl TypeSource {
    /// No types.
    pub(crate) const EMPTY: Self = Self { kind: SourceKind::None, value: 0, remaining: 0 };

    /// `count` types read as `kind` from `offset`, or none.
    pub(crate) const fn sequence(kind: SourceKind, offset: usize, count: u32) -> Self {
        if count == 0 {
            return Self::EMPTY;
        }
        Self { kind, value: offset, remaining: count }
    }

    /// The one type `type_id`.
    pub(crate) const fn single(type_id: TypeId) -> Self {
        Self { kind: SourceKind::Single, value: type_id.index(), remaining: 1 }
    }

    /// Takes the next type, or `None` when none is left.
    pub(crate) fn take(
        &mut self,
        metadata: &MetadataView<'_, '_>,
    ) -> Result<Option<TypeId>, EncodeError> {
        let Some(left) = self.remaining.checked_sub(1) else {
            if self.kind != SourceKind::None {
                return Err(EncodeError::InvalidCursor);
            }
            return Ok(None);
        };
        let type_id = match self.kind {
            SourceKind::None => return Err(EncodeError::InvalidCursor),
            SourceKind::Field => {
                metadata.next_field_type(&mut self.value).map_err(encoder::looked_up)?
            }
            SourceKind::Parameter => {
                metadata.next_parameter_type(&mut self.value).map_err(encoder::looked_up)?
            }
            SourceKind::TypeId => {
                metadata.next_type_id(&mut self.value).map_err(encoder::looked_up)?
            }
            SourceKind::Single => {
                let Ok(raw) = u32::try_from(self.value) else {
                    return Err(EncodeError::InvalidCursor);
                };
                TypeId::new(raw)
            }
        };
        self.remaining = left;
        if left == 0 {
            *self = Self::EMPTY;
        }
        Ok(Some(type_id))
    }
}

/// Returns where the part types of a key of `selected` are read.
pub(crate) fn storage_type(
    metadata: &MetadataView<'_, '_>,
    selected: &StorageKeyEncoding,
) -> Result<TypeSource, EncodeError> {
    if selected.field_count == 0 {
        if selected.key_ty.is_some() {
            return Err(EncodeError::InvalidValue);
        }
        return Ok(TypeSource::EMPTY);
    }
    let Some(key_ty) = selected.key_ty else { return Err(EncodeError::InvalidValue) };
    let count = cast::widen_u32_to_usize(selected.field_count);
    let source = match query::key_fields(metadata, key_ty, count).map_err(encoder::looked_up)? {
        KeyTypes::Single(type_id) => TypeSource::single(type_id),
        KeyTypes::Fields(fields) => {
            let offset =
                metadata.byte_slice_ref(fields.bytes()).map_err(encoder::looked_up)?.offset;
            TypeSource::sequence(SourceKind::Field, offset, selected.field_count)
        }
        KeyTypes::Items(items) => {
            let offset = metadata.byte_slice_ref(items.bytes()).map_err(encoder::looked_up)?.offset;
            TypeSource::sequence(SourceKind::TypeId, offset, selected.field_count)
        }
    };
    Ok(source)
}
