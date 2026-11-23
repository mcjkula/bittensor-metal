//! The pallet directory: each pallet found by name through its hash, and its storage entries
//! found by name through their sorted hashes.

use crate::cast;
use crate::decode::encoding::CallEncoding;
use crate::decode::pallet::{
    self, Constant, Pallet, PalletEnum, Storage, StorageEntry, ViewFunction,
};
use crate::decode::resolve::TypeTables;
use crate::decode::table::{self, DirectoryPallet, NameOffset};
use crate::decode::{self, DecodeError, QueryError, Scope, VariantError, fill};
use crate::registry::sequence::{Counted, Element as _};
use crate::registry::variant::{Variant, Variants};
use crate::registry::wire::{self, ViewError};
use crate::registry::{TypeDef, TypeId, name};

/// A storage entry and the storage prefix of its pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageEntryRef<'metadata> {
    /// The pallet's storage prefix.
    pub prefix: &'metadata [u8],
    /// The entry.
    pub entry: StorageEntry<'metadata>,
}

/// A call of a pallet: the pallet index and the call's variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PalletCallRef<'metadata> {
    /// The pallet index.
    pub pallet_index: u8,
    /// The call's variant of the pallet's call enum.
    pub call: Variant<'metadata>,
}

/// The pallet directory of a decoded metadata and the storage offsets it points into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Directory<'metadata> {
    /// The whole metadata.
    bytes: &'metadata [u8],
    /// The version and registry size the pallets decode against.
    scope: Scope,
    /// One record per pallet, in declaration order.
    pallets: &'metadata [[u8; table::DIRECTORY_PALLET_BYTES]],
    /// The name offset of each storage entry, each pallet's sorted by hash.
    storage: &'metadata [[u8; table::NAME_OFFSET_BYTES]],
}

/// A pallet of the directory, where its storage offsets start and where its name ends.
#[derive(Debug, Clone, Copy)]
struct Located {
    /// The directory record.
    pallet: DirectoryPallet,
    /// Start of the pallet's storage offsets.
    storage_start: usize,
    /// Offset just past the pallet's name.
    name_end: usize,
}

impl<'metadata> Directory<'metadata> {
    /// Returns the directory `pallets` and `storage` of `bytes`.
    pub(crate) const fn new(
        bytes: &'metadata [u8],
        scope: Scope,
        pallets: &'metadata [[u8; table::DIRECTORY_PALLET_BYTES]],
        storage: &'metadata [[u8; table::NAME_OFFSET_BYTES]],
    ) -> Self {
        Self { bytes, scope, pallets, storage }
    }

    /// Returns the storage entry `entry_name` of the pallet `pallet_name`, if both exist.
    pub(crate) fn storage_entry_by_name(
        &self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Option<StorageEntryRef<'metadata>>, QueryError> {
        let Some(found) = self.locate(pallet_name)? else { return Ok(None) };
        let Some(input) = self.bytes.get(found.name_end..) else {
            return Err(QueryError::Malformed);
        };
        let (present, after_flag) = wire::boolean(input).map_err(decode::unreadable)?;
        if !present {
            return Ok(None);
        }
        let (prefix, _) = wire::text(after_flag).map_err(decode::unreadable)?;
        let target_hash = name::hash(entry_name);
        let offsets = self.storage_of(&found)?;
        let low = offsets.partition_point(|&record| name_hash(record) < target_hash);
        let Some(candidates) = offsets.get(low..) else { return Err(QueryError::Malformed) };
        for &record in candidates {
            let offset = NameOffset::from_wire(record);
            if offset.name_hash != target_hash {
                break;
            }
            let entry_name_found = fill::storage_name_at(self.bytes, offset.byte_offset)
                .map_err(decode::undecodable)?;
            if entry_name_found == entry_name {
                let entry_input = self.starting_at(offset.byte_offset)?;
                let (entry, _) =
                    StorageEntry::decode(entry_input, self.scope).map_err(decode::undecodable)?;
                return Ok(Some(StorageEntryRef { prefix, entry }));
            }
        }
        Ok(None)
    }

    /// Returns whether the pallet `pallet_name` defines the call `call_name`, reading only the
    /// indexed variant names without decoding call fields or docs.
    pub(crate) fn has_call(
        &self,
        types: &TypeTables<'metadata>,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<bool, QueryError> {
        let Some(found) = self.locate(pallet_name)? else { return Ok(false) };
        let Some(calls_ty) = found.pallet.calls_ty else { return Ok(false) };
        let Ok(TypeDef::Variant(variants)) = types.resolve_definition(calls_ty) else {
            return Err(QueryError::Malformed);
        };
        Ok(variants.index_by_name(call_name).map_err(decode::unreadable)?.is_some())
    }

    /// Returns the call `call_name` of the pallet `pallet_name`, if both exist.
    pub(crate) fn call_by_name(
        &self,
        types: &TypeTables<'metadata>,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<PalletCallRef<'metadata>>, QueryError> {
        let Some(found) = self.locate(pallet_name)? else { return Ok(None) };
        let Some(calls_ty) = found.pallet.calls_ty else { return Ok(None) };
        let Ok(TypeDef::Variant(variants)) = types.resolve_definition(calls_ty) else {
            return Err(QueryError::Malformed);
        };
        let Some(call) = variants.by_name(call_name).map_err(decode::unreadable)? else {
            return Ok(None);
        };
        Ok(Some(PalletCallRef { pallet_index: found.pallet.index, call }))
    }

    /// Returns what encoding the call `call_name` of the pallet `pallet_name` needs, if both
    /// exist.
    pub(crate) fn call_encoding(
        &self,
        types: &TypeTables<'metadata>,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<CallEncoding>, QueryError> {
        let Some(found) = self.locate(pallet_name)? else { return Ok(None) };
        let Some(calls_ty) = found.pallet.calls_ty else { return Ok(None) };
        let call = match types.variants(calls_ty).and_then(|variants| named(&variants, call_name)) {
            Ok(Some(call)) => call,
            Ok(None) => return Ok(None),
            Err(VariantError::UnknownType) => return Err(QueryError::UnknownType),
            Err(
                VariantError::NotVariant | VariantError::Malformed | VariantError::VariantNotFound,
            ) => return Err(QueryError::Malformed),
        };
        let found_call = PalletCallRef { pallet_index: found.pallet.index, call };
        Ok(Some(CallEncoding::locate(self.bytes, &found_call)?))
    }

    /// Returns the constant `constant_name` of the pallet `pallet_name`, if both exist.
    pub(crate) fn constant_by_names(
        &self,
        pallet_name: &[u8],
        constant_name: &[u8],
    ) -> Result<Option<Constant<'metadata>>, QueryError> {
        let Some(found) = self.pallet_by_name(pallet_name)? else { return Ok(None) };
        found.constant_by_name(constant_name).map_err(decode::undecodable)
    }

    /// Returns the event or error type of the pallet `pallet_name`, if it has one, without
    /// staging a full [`Pallet`] on the stack.
    pub(crate) fn pallet_enum_type_by_name(
        &self,
        pallet_name: &[u8],
        which: PalletEnum,
    ) -> Result<Option<TypeId>, QueryError> {
        let Some(found) = self.locate(pallet_name)? else { return Ok(None) };
        let after_storage = self.skip_storage_after_name(&found)?;
        pallet::enum_type_after_storage(after_storage, self.scope, which)
            .map_err(decode::undecodable)
    }

    /// Returns the view function `function_name` of the pallet `pallet_name`, if both exist.
    pub(crate) fn view_function_by_names(
        &self,
        pallet_name: &[u8],
        function_name: &[u8],
    ) -> Result<Option<ViewFunction<'metadata>>, QueryError> {
        let Some(found) = self.locate(pallet_name)? else { return Ok(None) };
        let after_storage = self.skip_storage_after_name(&found)?;
        let view_functions = pallet::view_functions_after_storage(after_storage, self.scope)
            .map_err(decode::undecodable)?;
        ViewFunction::by_name(&view_functions, function_name).map_err(decode::undecodable)
    }

    /// Returns the pallet `name`, decoded, if there is one.
    pub(crate) fn pallet_by_name(
        &self,
        name: &[u8],
    ) -> Result<Option<Pallet<'metadata>>, QueryError> {
        let Some(found) = self.locate(name)? else { return Ok(None) };
        let offsets = self.storage_of(&found)?;
        let start = cast::widen_u32_to_usize(found.pallet.name.byte_offset);
        let Some(input) = self.bytes.get(start..) else { return Err(QueryError::Malformed) };
        let decoded = decode_with_storage_offsets(self.bytes, input, self.scope, offsets);
        Ok(Some(decoded.map_err(decode::undecodable)?))
    }

    /// Returns the pallet at `position` of the declaration order, decoded, or `None` past the
    /// last.
    pub(crate) fn pallet_at(
        &self,
        position: usize,
    ) -> Result<Option<Pallet<'metadata>>, QueryError> {
        let Some(&record) = self.pallets.get(position) else { return Ok(None) };
        let pallet = DirectoryPallet::from_wire(&record);
        let input = self.starting_at(pallet.name.byte_offset)?;
        Ok(Some(Pallet::decode(input, self.scope).map_err(decode::undecodable)?.0))
    }

    /// Skips a located pallet's storage section using its indexed storage entry offsets, returning
    /// the slice starting immediately after storage.
    fn skip_storage_after_name(&self, found: &Located) -> Result<&'metadata [u8], QueryError> {
        let offsets = self.storage_of(found)?;
        let Some(after_name) = self.bytes.get(found.name_end..) else {
            return Err(QueryError::Malformed);
        };
        let (present, after_flag) = wire::boolean(after_name).map_err(decode::unreadable)?;
        if !present {
            return Ok(after_flag);
        }
        let (_, after_prefix) = wire::text(after_flag).map_err(decode::unreadable)?;
        let (count, entries_start) = wire::length(after_prefix).map_err(decode::unreadable)?;
        let count = cast::widen_u32_to_usize(count);
        if count != offsets.len() {
            return Err(QueryError::Malformed);
        }
        let start = wire::consumed(self.bytes, entries_start);
        let mut last = start;
        for &record in offsets {
            last = last.max(cast::widen_u32_to_usize(NameOffset::from_wire(record).byte_offset));
        }
        let after = self.bytes.get(last..).ok_or(QueryError::Malformed)?;
        if count == 0 {
            Ok(after)
        } else {
            Ok(StorageEntry::decode(after, self.scope).map_err(decode::undecodable)?.1)
        }
    }

    /// Finds the pallet `name` by hash, then by name.
    fn locate(&self, name: &[u8]) -> Result<Option<Located>, QueryError> {
        let target_hash = name::hash(name);
        let mut storage_start: usize = 0;
        for &record in self.pallets {
            let pallet = DirectoryPallet::from_wire(&record);
            if pallet.name.name_hash == target_hash
                && let Some(name_end) = self.name_end_if(&pallet, name)?
            {
                return Ok(Some(Located { pallet, storage_start, name_end }));
            }
            storage_start = cast::widen_u32_to_usize(pallet.storage_end);
        }
        Ok(None)
    }

    /// Returns the offset past the name of `pallet` when it is `name`.
    fn name_end_if(
        &self,
        pallet: &DirectoryPallet,
        name: &[u8],
    ) -> Result<Option<usize>, QueryError> {
        let name_input = self.starting_at(pallet.name.byte_offset)?;
        let (current, rest) = wire::text(name_input).map_err(decode::unreadable)?;
        if current != name {
            return Ok(None);
        }
        Ok(Some(wire::consumed(self.bytes, rest)))
    }

    /// Returns the metadata from `offset` on.
    fn starting_at(&self, offset: u32) -> Result<&'metadata [u8], QueryError> {
        self.bytes.get(cast::widen_u32_to_usize(offset)..).ok_or(QueryError::Malformed)
    }

    /// Returns the storage offsets of the pallet `found`.
    fn storage_of(
        &self,
        found: &Located,
    ) -> Result<&'metadata [[u8; table::NAME_OFFSET_BYTES]], QueryError> {
        let end = cast::widen_u32_to_usize(found.pallet.storage_end);
        if found.storage_start > end {
            return Err(QueryError::Malformed);
        }
        self.storage.get(found.storage_start..end).ok_or(QueryError::Malformed)
    }
}

/// Decodes the pallet at the front of `input` with its storage entries given by `offsets`: the
/// pallet's entries are skipped to the last one rather than read in order.
fn decode_with_storage_offsets<'bytes>(
    bytes: &'bytes [u8],
    input: &'bytes [u8],
    scope: Scope,
    offsets: &[[u8; table::NAME_OFFSET_BYTES]],
) -> Result<Pallet<'bytes>, DecodeError> {
    let (name, rest) = wire::text(input).map_err(decode::malformed)?;
    let (present, after_flag) = wire::boolean(rest).map_err(decode::malformed)?;
    if !present {
        return Ok(pallet::decode_after_storage(after_flag, scope, name, None)?.0);
    }
    let (prefix, after_prefix) = wire::text(after_flag).map_err(decode::malformed)?;
    let (count, entries_input) = wire::length(after_prefix).map_err(decode::malformed)?;
    if cast::widen_u32_to_usize(count) != offsets.len() {
        return Err(DecodeError::Malformed);
    }
    let start = wire::consumed(bytes, entries_input);
    let mut last = start;
    for &record in offsets {
        last = last.max(cast::widen_u32_to_usize(NameOffset::from_wire(record).byte_offset));
    }
    let Some(mut after) = bytes.get(last..) else { return Err(DecodeError::Malformed) };
    if count != 0 {
        after = StorageEntry::decode(after, scope)?.1;
    }
    let Some(entries) = bytes.get(start..wire::consumed(bytes, after)) else {
        return Err(DecodeError::Malformed);
    };
    let storage = Storage { prefix, entries: Counted::from_parts(count, entries, scope) };
    Ok(pallet::decode_after_storage(after, scope, name, Some(&storage))?.0)
}

/// Returns the name hash of a storage offset record.
const fn name_hash(record: [u8; table::NAME_OFFSET_BYTES]) -> u32 {
    NameOffset::from_wire(record).name_hash
}

/// Returns the variant `name` of `variants`, if there is one.
fn named<'bytes>(
    variants: &Variants<'bytes>,
    name: &[u8],
) -> Result<Option<Variant<'bytes>>, VariantError> {
    variants.by_name(name).map_err(variant_unreadable)
}

/// Maps a malformed view to a failed variant lookup.
const fn variant_unreadable(_: ViewError) -> VariantError {
    VariantError::Malformed
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;
    use crate::decode::census;
    use crate::decode::layout::Layout;

    /// Asserts that `offsets` are sorted by hash and offset and that each hash is its name's.
    fn assert_sorted_by_hash(offsets: &[[u8; table::NAME_OFFSET_BYTES]]) {
        for (index, &wire) in offsets.iter().enumerate() {
            let offset = NameOffset::from_wire(wire);
            let entry_name =
                fill::storage_name_at(subtensor_metadata::METADATA, offset.byte_offset).unwrap();
            assert_eq!(name::hash(entry_name), offset.name_hash);
            let Some(&previous) = index.checked_sub(1).and_then(|before| offsets.get(before))
            else {
                continue;
            };
            assert!(NameOffset::sort_key(previous) < NameOffset::sort_key(wire));
        }
    }

    #[test]
    fn the_pinned_directory_is_sorted_and_closed_under_lookup() {
        let mut work =
            alloc::vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
        let counted = census::count(subtensor_metadata::METADATA, &mut work).unwrap();
        let mut layout = Layout::split(&mut work, &counted.counts).unwrap();
        let filled = fill::workspace(
            subtensor_metadata::METADATA,
            counted.version,
            counted.registry,
            &mut layout,
        );
        assert_eq!(filled.unwrap().end, subtensor_metadata::METADATA.len());
        assert_eq!(layout.pallets.len(), 29);
        assert_eq!(layout.storage.len(), 473);
        let mut start = 0_usize;
        for &record in &*layout.pallets {
            let end = cast::widen_u32_to_usize(DirectoryPallet::from_wire(&record).storage_end);
            assert_sorted_by_hash(&layout.storage[start..end]);
            start = end;
        }
        let type_count = u32::try_from(counted.counts.type_count).unwrap();
        let scope = Scope { version: counted.version, type_count };
        let mut pallets = Vec::from(&*layout.pallets);
        let directory =
            Directory::new(subtensor_metadata::METADATA, scope, &pallets, layout.storage);
        assert!(directory.storage_entry_by_name(b"System", b"Account").unwrap().is_some());
        let past =
            u32::try_from(subtensor_metadata::METADATA.len()).unwrap().checked_add(1).unwrap();
        for record in &mut pallets {
            let mut pallet = DirectoryPallet::from_wire(record);
            if pallet.name.name_hash == name::hash(b"System") {
                pallet.name.byte_offset = past;
                *record = pallet.to_wire();
            }
        }
        let corrupted =
            Directory::new(subtensor_metadata::METADATA, scope, &pallets, layout.storage);
        assert_eq!(
            corrupted.storage_entry_by_name(b"System", b"Account"),
            Err(QueryError::Malformed)
        );
    }
}
