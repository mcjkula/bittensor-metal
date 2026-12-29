//! What encoding a call, a storage key, a runtime API call or a view function query needs, given
//! as offsets into the metadata so it outlives no borrow of it.

use core::num::TryFromIntError;

use crate::decode::directory::{PalletCallRef, StorageEntryRef};
use crate::decode::pallet::{MethodParam, StorageEntryType, ViewFunction};
use crate::decode::{self, QueryError};
use crate::registry::sequence::Counted;
use crate::registry::{TypeId, wire};

/// What encoding a call needs: its two indexes and where its fields are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallEncoding {
    /// The pallet index.
    pub pallet_index: u8,
    /// The call index within the pallet.
    pub call_index: u8,
    /// Offset of the call's first field in the metadata.
    pub next_field_offset: usize,
    /// Number of fields.
    pub field_count: u32,
}

impl CallEncoding {
    /// Locates the call `found` in `bytes`.
    pub(crate) fn locate(bytes: &[u8], found: &PalletCallRef<'_>) -> Result<Self, QueryError> {
        let fields = found.call.fields;
        Ok(Self {
            pallet_index: found.pallet_index,
            call_index: found.call.index,
            next_field_offset: wire::offset_in(bytes, fields.bytes())
                .map_err(decode::unreadable)?,
            field_count: fields.len(),
        })
    }
}

/// Where a sequence of runtime API or view function parameters is in the metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ParameterTypeSequenceRef {
    /// Offset of the first parameter.
    pub offset: usize,
    /// Number of parameters.
    pub count: u32,
}

impl ParameterTypeSequenceRef {
    /// Locates the parameters `params` in `bytes`.
    pub(crate) fn locate<'params>(
        bytes: &[u8],
        params: &Counted<'params, MethodParam<'params>>,
    ) -> Result<Self, QueryError> {
        Ok(Self {
            offset: wire::offset_in(bytes, params.bytes()).map_err(decode::unreadable)?,
            count: params.len(),
        })
    }
}

/// Where a byte string is in the metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteSliceRef {
    /// Offset of the first byte.
    pub offset: usize,
    /// Number of bytes.
    pub len: usize,
}

impl ByteSliceRef {
    /// No bytes.
    pub const EMPTY: Self = Self { offset: 0, len: 0 };

    /// Locates `source` in `bytes`.
    pub(crate) fn locate(bytes: &[u8], source: &[u8]) -> Result<Self, QueryError> {
        let offset = wire::offset_in(bytes, source).map_err(decode::unreadable)?;
        Ok(Self { offset, len: source.len() })
    }

    /// Returns the bytes this locates in `bytes`.
    pub(crate) const fn slice_of(self, bytes: &[u8]) -> Result<&[u8], QueryError> {
        let Some((_, tail)) = bytes.split_at_checked(self.offset) else {
            return Err(QueryError::Malformed);
        };
        let Some((slice, _)) = tail.split_at_checked(self.len) else {
            return Err(QueryError::Malformed);
        };
        Ok(slice)
    }
}

/// What encoding a storage key needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageKeyEncoding {
    /// The pallet's storage prefix.
    pub prefix: ByteSliceRef,
    /// The entry's name.
    pub name: ByteSliceRef,
    /// The key type of a map, or `None` for a plain entry.
    pub key_ty: Option<TypeId>,
    /// The hasher of each key part.
    pub hashers: ByteSliceRef,
    /// Number of key parts.
    pub field_count: u32,
}

/// What encoding a storage key and decoding its value need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageEntryEncoding {
    /// The value type.
    pub value_ty: TypeId,
    /// The key encoding.
    pub key: StorageKeyEncoding,
}

impl StorageEntryEncoding {
    /// Locates the storage entry `found` in `bytes`.
    pub(crate) fn locate(bytes: &[u8], found: &StorageEntryRef<'_>) -> Result<Self, QueryError> {
        let prefix = ByteSliceRef::locate(bytes, found.prefix)?;
        let name = ByteSliceRef::locate(bytes, found.entry.name)?;
        let key = match found.entry.ty {
            StorageEntryType::Plain(_) => StorageKeyEncoding {
                prefix,
                name,
                key_ty: None,
                hashers: ByteSliceRef::EMPTY,
                field_count: 0,
            },
            StorageEntryType::Map(map) => StorageKeyEncoding {
                prefix,
                name,
                key_ty: Some(map.key_ty),
                hashers: ByteSliceRef::locate(bytes, map.hashers)?,
                field_count: u32::try_from(map.hashers.len()).map_err(oversized)?,
            },
        };
        Ok(Self { value_ty: found.entry.ty.value_ty(), key })
    }
}

/// What encoding a view function query needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewFunctionEncoding {
    /// The parameters.
    pub params: ParameterTypeSequenceRef,
    /// The 32-byte query id.
    pub query_id: ByteSliceRef,
    /// The result type.
    pub output_ty: TypeId,
}

impl ViewFunctionEncoding {
    /// Locates the view function `function` in `bytes`.
    pub(crate) fn locate(bytes: &[u8], function: &ViewFunction<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            params: ParameterTypeSequenceRef::locate(bytes, &function.params)?,
            query_id: ByteSliceRef::locate(bytes, function.query_id)?,
            output_ty: function.output_ty,
        })
    }
}

/// The SCALE value of a constant and its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PalletConstantMetadata<'metadata> {
    /// The constant's type.
    pub type_id: TypeId,
    /// The constant's SCALE value.
    pub encoded: &'metadata [u8],
}

/// Maps a hasher count beyond `u32` to malformed metadata.
const fn oversized(_: TryFromIntError) -> QueryError {
    QueryError::Malformed
}
