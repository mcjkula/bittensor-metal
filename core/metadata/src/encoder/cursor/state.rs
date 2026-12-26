//! Checks that an encoder's state outside the current field is one an encoder reaches.

use crate::decode::encoding::ByteSliceRef;
use crate::decode::open::MetadataView;
use crate::decode::pallet::{self, StorageHasher};
use crate::encoder::EncodeError;
use crate::encoder::cursor::Header;
use crate::encoder::position::Position;
use crate::encoder::source::{self, SourceKind, Target, TypeSource};
use crate::{cast, storage};

/// Checks the state outside the current field, and that what it locates is in the metadata,
/// and returns the target.
pub(crate) fn outer<'header>(
    metadata: &MetadataView<'_, '_>,
    position: &Position,
    header: &'header Header,
) -> Result<&'header Target, EncodeError> {
    let target = offsets(position, header, counters(position, header)?)?;
    let source = header.type_source;
    let unlocated = ByteSliceRef { offset: source.value, len: 0 };
    if source.remaining != 0 && metadata.byte_slice(unlocated).is_err() {
        return Err(EncodeError::InvalidCursor);
    }
    let located = match *target {
        Target::Generic | Target::Call { pallet_index: _, call_index: _ } | Target::ApiParams => {
            true
        }
        Target::StorageKey { prefix, name, hashers } => {
            hashers_located(metadata, header, hashers)
                && metadata.byte_slice(prefix).is_ok()
                && metadata.byte_slice(name).is_ok()
        }
        Target::ViewFunctionParams { query_id } => {
            query_id.len == pallet::QUERY_ID_BYTES && metadata.byte_slice(query_id).is_ok()
        }
    };
    if !located {
        return Err(EncodeError::InvalidCursor);
    }
    Ok(target)
}

/// Returns whether `hashers` holds one known hasher per field.
fn hashers_located(
    metadata: &MetadataView<'_, '_>,
    header: &Header,
    hashers: ByteSliceRef,
) -> bool {
    let Ok(indexes) = metadata.byte_slice(hashers) else { return false };
    if indexes.len() != cast::widen_u32_to_usize(header.field_count) {
        return false;
    }
    if header.field_index >= header.field_count {
        return true;
    }
    let index = indexes.get(cast::widen_u32_to_usize(header.field_index));
    index.copied().and_then(StorageHasher::try_from_index).is_some()
}

/// Checks that the field counters and the type source agree, and returns the target.
fn counters<'header>(
    position: &Position,
    header: &'header Header,
) -> Result<&'header Target, EncodeError> {
    let target = &header.target;
    if header.field_index > header.field_count {
        return Err(EncodeError::InvalidCursor);
    }
    let inner_done = position.done()?;
    let source = header.type_source;
    if source.remaining == 0 && source.value != 0 {
        return Err(EncodeError::InvalidCursor);
    }
    let agrees = if header.field_index == header.field_count {
        inner_done && source == TypeSource::EMPTY
    } else {
        let after = header.field_count.saturating_sub(header.field_index).saturating_sub(1);
        !inner_done && source.remaining == after && source_agrees(target, source)
    };
    if !agrees {
        return Err(EncodeError::InvalidCursor);
    }
    Ok(target)
}

/// Returns whether the types left in `source` are read as `target` reads them.
const fn source_agrees(target: &Target, source: TypeSource) -> bool {
    if source.remaining == 0 {
        return matches!(source.kind, SourceKind::None);
    }
    match *target {
        Target::Generic => false,
        Target::Call { pallet_index: _, call_index: _ } => matches!(source.kind, SourceKind::Field),
        Target::StorageKey { prefix: _, name: _, hashers: _ } => {
            matches!(source.kind, SourceKind::Field | SourceKind::TypeId)
        }
        Target::ApiParams | Target::ViewFunctionParams { query_id: _ } => {
            matches!(source.kind, SourceKind::Parameter)
        }
    }
}

/// Checks the offsets against the target and returns it.
fn offsets<'header>(
    position: &Position,
    header: &Header,
    target: &'header Target,
) -> Result<&'header Target, EncodeError> {
    let agrees = match *target {
        Target::Generic => header.field_count == 1 && plain_offsets(header),
        Target::Call { pallet_index: _, call_index: _ } => {
            header.cursor_offset >= source::CALL_PREFIX_BYTES && plain_offsets(header)
        }
        Target::ViewFunctionParams { query_id } => {
            header.cursor_offset >= query_id.len && plain_offsets(header)
        }
        Target::ApiParams => plain_offsets(header),
        Target::StorageKey { prefix: _, name: _, hashers: _ } => staged_offsets(position, header),
    };
    if !agrees {
        return Err(EncodeError::InvalidCursor);
    }
    Ok(target)
}

/// Returns whether everything written is final output, as it is outside a storage key.
const fn plain_offsets(header: &Header) -> bool {
    header.final_written == header.cursor_offset && header.field_start == 0
}

/// Returns whether the staged part of a storage key lies after the final output and its
/// staging room.
fn staged_offsets(position: &Position, header: &Header) -> bool {
    let written_ok = if header.field_index == 0 {
        header.final_written == 0
    } else {
        header.final_written >= storage::PREFIX_BYTES
    };
    let ordered = written_ok
        && header.final_written <= header.cursor_offset
        && header.field_start <= header.cursor_offset;
    if !ordered {
        return false;
    }
    if position.frame_count == 0 {
        return true;
    }
    let minimum = header.final_written.checked_add(header.staging_reserve());
    minimum.is_some_and(|least| header.field_start >= least)
}
