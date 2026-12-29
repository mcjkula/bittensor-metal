//! The second pass over metadata: one decode that writes every workspace table at its final
//! place and runs the checks that need the workspace.

use bittensor_scale::compact;

use crate::cast;
use crate::decode::extrinsic::{self, CompactIndexes, ExtensionOrder, ExtrinsicMetadata};
use crate::decode::header::Version;
use crate::decode::layout::{self, Layout};
use crate::decode::pallet::{self, Constant};
use crate::decode::table::{
    self, DirectoryPallet, NameOffset, SizeClass, TypeChild, TypeOffset, TypeSummary,
};
use crate::decode::{self, DecodeError, Scope, api, configuration};
use crate::registry::name::{self, NameScratch};
use crate::registry::sequence::Counted;
use crate::registry::variant::{self, Variant, VariantIndexing, VariantRecord};
use crate::registry::{self, Primitive, TypeId, TypeKind, field, portable, wire};

/// A pallet index no pallet holds yet.
const NO_PALLET: u16 = u16::MAX;

/// Words in the 256-bit seen-pallet bit set.
const SEEN_WORDS: usize = 8;

/// Bits per word in the seen-pallet bit set.
const SEEN_WORD_BITS: u8 = 32;

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// What the fill learned besides the tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Filled<'bytes> {
    /// The extrinsic metadata.
    pub extrinsic: ExtrinsicMetadata<'bytes>,
    /// The `System` pallet's `Version` constant, if it has one.
    pub version: Option<Constant<'bytes>>,
    /// The `System` pallet's `SS58Prefix` constant, if it has one.
    pub ss58_prefix: Option<Constant<'bytes>>,
    /// Offset of the extrinsic metadata.
    pub extrinsic_offset: usize,
    /// Offset of the runtime APIs.
    pub runtime_apis_offset: usize,
    /// The outer call type.
    pub call_ty: TypeId,
    /// Offset just past the last item decoded.
    pub end: usize,
}

/// The `System` constants the core reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PalletConstants<'bytes> {
    /// The runtime version constant.
    pub version: Option<Constant<'bytes>>,
    /// The SS58 prefix constant.
    pub ss58_prefix: Option<Constant<'bytes>>,
}

impl<'bytes> PalletConstants<'bytes> {
    /// Keeps `constant` when it is one the core reads.
    fn keep(&mut self, constant: &Constant<'bytes>) {
        if constant.name == configuration::VERSION_CONSTANT {
            self.version = Some(*constant);
        } else if constant.name == configuration::SS58_PREFIX_CONSTANT {
            self.ss58_prefix = Some(*constant);
        } else {
            // Every other `System` constant belongs to the exact-runtime interface.
        }
    }
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The tables the type registry fills.
#[derive(Debug)]
struct RegistryTables<'tables, 'names, 'bytes> {
    /// Where each type sits.
    type_offsets: &'tables mut [[u8; table::TYPE_OFFSET_BYTES]],
    /// The summary of each type.
    summaries: &'tables mut [[u8; table::TYPE_SUMMARY_BYTES]],
    /// The fields and items of every composite and tuple.
    children: &'tables mut [[u8; table::TYPE_CHILD_BYTES]],
    /// One record per variant.
    variant_records: &'tables mut [[u8; variant::VARIANT_RECORD_BYTES]],
    /// The field types of every variant.
    variant_children: &'tables mut [[u8; registry::TYPE_ID_BYTES]],
    /// The name scratch.
    names: &'tables mut NameScratch<'names, 'bytes>,
}

/// How far the registry pass has written each child table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Written {
    /// Child records written.
    children: usize,
    /// Variant records the enums indexed.
    records: usize,
    /// Variant field types written.
    variant_children: usize,
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The tables the pallet pass fills.
#[derive(Debug)]
pub(crate) struct PalletTables<'tables> {
    /// One record per pallet.
    pub directory: &'tables mut [[u8; table::DIRECTORY_PALLET_BYTES]],
    /// The name offset of each storage entry.
    pub storage_offsets: &'tables mut [[u8; table::NAME_OFFSET_BYTES]],
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The state of the pallet pass.
#[derive(Debug)]
struct PalletFill<'tables, 'bytes> {
    /// The whole metadata.
    bytes: &'bytes [u8],
    /// The version and registry size the pallets decode against.
    scope: Scope,
    /// The name offset of each storage entry.
    storage_offsets: &'tables mut [[u8; table::NAME_OFFSET_BYTES]],
    /// Storage offsets written.
    storage_index: usize,
    /// The `System` constants found.
    constants: PalletConstants<'bytes>,
}

impl<'bytes> PalletFill<'_, 'bytes> {
    /// Decodes one pallet, writing its storage offsets, and returns its directory record.
    fn pallet(
        &mut self,
        input: &'bytes [u8],
        names: &mut NameScratch<'_, '_>,
    ) -> Result<(DirectoryPallet, &'bytes [u8]), DecodeError> {
        let offset = wire::consumed(self.bytes, input);
        let (pallet_name, after_name) = wire::bytes(input).map_err(decode::malformed)?;
        let after_storage = self.read_storage(after_name)?;
        let (calls_ty, after_calls) =
            pallet::decode_optional_enum_type_unchecked(after_storage, self.scope)?;
        let (_, after_event) =
            pallet::decode_optional_enum_type_unchecked(after_calls, self.scope)?;
        let after_constants = self.read_constants(pallet_name, after_event, names)?;
        let (_, after_error) =
            pallet::decode_optional_enum_type_unchecked(after_constants, self.scope)?;
        let after_views = match self.scope.version {
            Version::V15 => after_error,
            Version::V16 => {
                let after_types =
                    pallet::skip_associated_types_unchecked(after_error, self.scope.type_count)?;
                validate_view_functions_raw(after_types, self.scope.type_count, names)?
            }
        };
        let (index, after_index) = wire::byte(after_views).map_err(decode::malformed)?;
        let after_docs = wire::skip_strings_unchecked(after_index).map_err(decode::malformed)?;
        let rest = pallet::skip_item_deprecation_unchecked(after_docs, self.scope.version)?;
        let record = DirectoryPallet {
            name: NameOffset::try_new(offset, pallet_name).map_err(decode::malformed)?,
            calls_ty,
            storage_end: u32::try_from(self.storage_index).map_err(rejected)?,
            index,
        };
        Ok((record, rest))
    }

    /// Decodes a pallet's optional storage, writing the name offsets of its entries sorted by
    /// hash, and rejects a repeated entry name.
    fn read_storage(&mut self, input: &'bytes [u8]) -> Result<&'bytes [u8], DecodeError> {
        let (present, after_flag) = wire::boolean(input).map_err(decode::malformed)?;
        if !present {
            return Ok(after_flag);
        }
        let (_, after_prefix) = wire::bytes(after_flag).map_err(decode::malformed)?;
        let (entry_count, mut rest) = wire::length(after_prefix).map_err(decode::malformed)?;
        let end = self.storage_index.saturating_add(cast::widen_u32_to_usize(entry_count));
        let Some(entries) = self.storage_offsets.get_mut(self.storage_index..end) else {
            return Err(DecodeError::Malformed);
        };
        for entry in entries.iter_mut() {
            let entry_offset = wire::consumed(self.bytes, rest);
            let (entry_name, after_entry) =
                pallet::decode_storage_entry_name_unchecked(rest, self.scope)?;
            rest = after_entry;
            *entry =
                NameOffset::try_new(entry_offset, entry_name).map_err(decode::malformed)?.to_wire();
        }
        self.storage_index = end;
        sort_storage_names(self.bytes, entries)?;
        Ok(rest)
    }

    /// Decodes a pallet's constants, keeping the `System` ones the core reads, and rejects a
    /// repeated constant name.
    fn read_constants(
        &mut self,
        pallet_name: &[u8],
        input: &'bytes [u8],
        names: &mut NameScratch<'_, '_>,
    ) -> Result<&'bytes [u8], DecodeError> {
        let (constant_count, mut rest) = wire::length(input).map_err(decode::malformed)?;
        names.reset();
        for _ in 0..constant_count {
            let (constant, after_constant) = pallet::decode_constant_unchecked(rest, self.scope)?;
            rest = after_constant;
            names.add(constant.name).map_err(decode::malformed)?;
            if pallet_name == configuration::SYSTEM_PALLET {
                self.constants.keep(&constant);
            }
        }
        names.finish().map_err(decode::malformed)?;
        Ok(rest)
    }
}

/// The type tables the call mapping reads.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CallTypes<'tables> {
    /// Where each type sits.
    pub offsets: &'tables [[u8; table::TYPE_OFFSET_BYTES]],
    /// The summary of each type.
    pub summaries: &'tables [[u8; table::TYPE_SUMMARY_BYTES]],
}

impl CallTypes<'_> {
    /// Returns the summary of `ty` when it is an enum.
    fn variant_summary(&self, ty: TypeId) -> Result<(TypeSummary, TypeOffset), DecodeError> {
        let Some(&summary) = self.summaries.get(ty.index()) else {
            return Err(DecodeError::Malformed);
        };
        let summary = TypeSummary::decode(&summary).map_err(decode::malformed)?;
        if summary.kind != TypeKind::Variant {
            return Err(DecodeError::Malformed);
        }
        let Some(&offset) = self.offsets.get(ty.index()) else {
            return Err(DecodeError::Malformed);
        };
        Ok((summary, TypeOffset::from_wire(offset)))
    }
}

/// Decodes `bytes` again from its registry, which `version` heads, writing every table of
/// `layout` and running the checks that need them.
pub(crate) fn workspace<'bytes>(
    bytes: &'bytes [u8],
    version: Version,
    registry: &'bytes [u8],
    layout: &mut Layout<'_>,
) -> Result<Filled<'bytes>, DecodeError> {
    let (type_count, rest) = wire::length(registry).map_err(decode::malformed)?;
    if cast::widen_u32_to_usize(type_count) != layout.type_offsets.len() {
        return Err(DecodeError::Malformed);
    }
    let scope = Scope { version, type_count };
    let names_len = layout.names;
    let mut names = NameScratch::new(bytes, layout::names(layout.shared, names_len));
    let mut tables = RegistryTables {
        type_offsets: layout.type_offsets,
        summaries: layout.summaries,
        children: layout.children,
        variant_records: layout.variant_records,
        variant_children: layout.variant_children,
        names: &mut names,
    };
    let rest = registry_tables(bytes, rest, type_count, &mut tables)?;
    let (_, rest) = wire::length(rest).map_err(decode::malformed)?;
    let mut pallet_tables =
        PalletTables { directory: layout.pallets, storage_offsets: layout.storage };
    let (constants, rest) = pallets(bytes, rest, scope, &mut names, &mut pallet_tables)?;
    let extrinsic_offset = wire::consumed(bytes, rest);
    let (extrinsic, rest) = extrinsic::decode(rest, type_count, version)?;
    let rest = match version {
        Version::V15 => wire::type_id(rest, type_count).map_err(decode::malformed)?.1,
        Version::V16 => rest,
    };
    let runtime_apis_offset = wire::consumed(bytes, rest);
    let rest = validate_runtime_apis_raw(rest, scope, &mut names)?;
    let (outer, rest) = api::decode_outer_enums(rest, type_count)?;
    let rest = validate_custom_values_raw(rest, type_count, &mut names)?;
    validate_transaction_extensions(bytes, &extrinsic, &mut names, layout.extension_offsets)?;
    let types = CallTypes { offsets: layout.type_offsets, summaries: layout.summaries };
    validate_call_mapping(bytes, &types, layout.pallets, &extrinsic, outer.call)?;
    Ok(Filled {
        extrinsic,
        version: constants.version,
        ss58_prefix: constants.ss58_prefix,
        extrinsic_offset,
        runtime_apis_offset,
        call_ty: outer.call,
        end: wire::consumed(bytes, rest),
    })
}

/// Decodes the type registry, writing the offset and summary of each type, the children of
/// each composite and tuple, and the records and field types of each enum.
fn registry_tables<'bytes>(
    bytes: &'bytes [u8],
    input: &'bytes [u8],
    type_count: u32,
    tables: &mut RegistryTables<'_, '_, '_>,
) -> Result<&'bytes [u8], DecodeError> {
    tables.type_offsets.fill(TypeOffset::UNSET.to_wire());
    let mut written = Written { children: 0, records: 0, variant_children: 0 };
    let mut rest = input;
    for _ in 0..type_count {
        rest = type_entry(bytes, rest, type_count, tables, &mut written)?;
    }
    Ok(rest)
}

/// Decodes one type of the registry and writes its tables without re-validating UTF-8 already
/// verified in pass 1.
fn type_entry<'bytes>(
    bytes: &'bytes [u8],
    input: &'bytes [u8],
    type_count: u32,
    tables: &mut RegistryTables<'_, '_, '_>,
    written: &mut Written,
) -> Result<&'bytes [u8], DecodeError> {
    let entry_offset = wire::consumed(bytes, input);
    let (type_id, after_header) =
        portable::decode_header_unchecked(input).map_err(decode::malformed)?;
    let after_params = portable::skip_type_params_unchecked(after_header, type_count)
        .map_err(decode::malformed)?;
    let definition_offset = wire::consumed(bytes, after_params);
    let index = type_id.index();
    let Some(slot) = tables.type_offsets.get(index) else { return Err(DecodeError::Malformed) };
    if TypeOffset::from_wire(*slot).entry_offset != TypeOffset::UNSET.entry_offset {
        return Err(DecodeError::Malformed);
    }
    let (summary, after_definition) =
        decode_type_def_for(bytes, after_params, type_count, tables, written)?;
    let offset = TypeOffset {
        entry_offset: u32::try_from(entry_offset).map_err(rejected)?,
        definition_offset: u32::try_from(definition_offset).map_err(rejected)?,
        definition_end: u32::try_from(wire::consumed(bytes, after_definition)).map_err(rejected)?,
    };
    put(offset.to_wire(), index, tables.type_offsets)?;
    put(summary.to_wire(), index, tables.summaries)?;
    wire::skip_strings_unchecked(after_definition).map_err(decode::malformed)
}

/// Decodes one type definition body during pass 2, writing composite/tuple children and variant
/// tables directly in a single pass.
fn decode_type_def_for<'bytes>(
    bytes: &'bytes [u8],
    input: &'bytes [u8],
    type_count: u32,
    tables: &mut RegistryTables<'_, '_, '_>,
    written: &mut Written,
) -> Result<(TypeSummary, &'bytes [u8]), DecodeError> {
    let (kind_index, rest) = wire::byte(input).map_err(decode::malformed)?;
    let Some(kind) = TypeKind::try_from_index(kind_index) else {
        return Err(DecodeError::UnknownTypeDef { index: kind_index });
    };
    match kind {
        TypeKind::Composite => {
            let child_start = u32::try_from(written.children).map_err(rejected)?;
            let (fields, after) = field::decode_fields_for_fill(
                rest,
                type_count,
                tables.names,
                Some((tables.children, &mut written.children)),
            )
            .map_err(decode::malformed)?;
            Ok((unvisited_summary(kind, fields.len(), child_start, 0), after))
        }
        TypeKind::Variant => {
            let records = tables.variant_records.get_mut(written.records..).unwrap_or(&mut []);
            let indexing = VariantIndexing { names: &mut *tables.names, records };
            let (count, after) = variant::decode_variants_for_fill(rest, type_count, indexing)
                .map_err(decode::malformed)?;
            let record_start = u32::try_from(written.records).map_err(rejected)?;
            let child_start = written.variant_children;
            write_variant_children(bytes, count, type_count, tables, written)?;
            Ok((unvisited_summary(kind, count, record_start, child_start), after))
        }
        TypeKind::Sequence | TypeKind::Compact => {
            let (ty, after) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
            Ok((unvisited_summary(kind, ty.get(), 0, 0), after))
        }
        TypeKind::Array => {
            let (len, after_len) = wire::word(rest).map_err(decode::malformed)?;
            let (ty, after) = wire::type_id(after_len, type_count).map_err(decode::malformed)?;
            Ok((unvisited_summary(kind, len, ty.get(), 0), after))
        }
        TypeKind::Tuple => {
            let child_start = u32::try_from(written.children).map_err(rejected)?;
            let (count, after) = write_tuple_items(rest, type_count, tables.children, written)?;
            Ok((unvisited_summary(kind, count, child_start, 0), after))
        }
        TypeKind::Primitive => {
            let (prim_index, after) = wire::byte(rest).map_err(decode::malformed)?;
            let Some(primitive) = Primitive::try_from_index(prim_index) else {
                return Err(DecodeError::Malformed);
            };
            Ok((unvisited_summary(kind, u32::from(primitive.code()), 0, 0), after))
        }
        TypeKind::BitSequence => {
            let (store_type, after_store) =
                wire::type_id(rest, type_count).map_err(decode::malformed)?;
            let (order_type, after) =
                wire::type_id(after_store, type_count).map_err(decode::malformed)?;
            Ok((unvisited_summary(kind, store_type.get(), order_type.get(), 0), after))
        }
    }
}

/// Builds an initial unvisited [`TypeSummary`] from its kind and data slots.
const fn unvisited_summary(kind: TypeKind, data0: u32, data1: u32, data2: usize) -> TypeSummary {
    TypeSummary {
        data0,
        data1,
        data2,
        kind,
        fixed_depth: 0,
        fixed_state: SizeClass::Unvisited,
        accessible: 0,
    }
}

/// Decodes a tuple's type ids and writes one child record per item in a single pass.
fn write_tuple_items<'input>(
    input: &'input [u8],
    type_count: u32,
    children: &mut [[u8; table::TYPE_CHILD_BYTES]],
    written: &mut Written,
) -> Result<(u32, &'input [u8]), DecodeError> {
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    for _ in 0..count {
        let (item, after) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
        rest = after;
        put(TypeChild::item(item).to_wire(), written.children, children)?;
        written.children = written.children.saturating_add(1);
    }
    Ok((count, rest))
}

/// Writes the field types of the `count` variant records the enum just indexed.
fn write_variant_children(
    bytes: &[u8],
    count: u32,
    type_count: u32,
    tables: &mut RegistryTables<'_, '_, '_>,
    written: &mut Written,
) -> Result<(), DecodeError> {
    let end = written.records.saturating_add(cast::widen_u32_to_usize(count));
    let Some(records) = tables.variant_records.get(written.records..end) else {
        return Err(DecodeError::Malformed);
    };
    for &record in records {
        let offset = cast::widen_u32_to_usize(VariantRecord::from_wire(record).byte_offset());
        let Some(variant_input) = bytes.get(offset..) else { return Err(DecodeError::Malformed) };
        let (_, after_name) = wire::bytes(variant_input).map_err(decode::malformed)?;
        let (field_count, mut rest) = wire::length(after_name).map_err(decode::malformed)?;
        for _ in 0..field_count {
            let (found, after_field) =
                field::decode_unchecked(rest, type_count).map_err(decode::malformed)?;
            rest = after_field;
            put(found.ty.get().to_le_bytes(), written.variant_children, tables.variant_children)?;
            written.variant_children = written.variant_children.saturating_add(1);
        }
    }
    written.records = end;
    Ok(())
}

/// Decodes every pallet, writing its directory record and the sorted name offsets of its
/// storage entries, and checks that the names of each scope are distinct.
pub(crate) fn pallets<'bytes>(
    bytes: &'bytes [u8],
    input: &'bytes [u8],
    scope: Scope,
    names: &mut NameScratch<'_, '_>,
    tables: &mut PalletTables<'_>,
) -> Result<(PalletConstants<'bytes>, &'bytes [u8]), DecodeError> {
    let mut fill = PalletFill {
        bytes,
        scope,
        storage_offsets: &mut *tables.storage_offsets,
        storage_index: 0,
        constants: PalletConstants { version: None, ss58_prefix: None },
    };
    let mut rest = input;
    for item in tables.directory.iter_mut() {
        let (record, after_pallet) = fill.pallet(rest, names)?;
        *item = record.to_wire();
        rest = after_pallet;
    }
    if fill.storage_index != fill.storage_offsets.len() {
        return Err(DecodeError::Malformed);
    }
    names.reset();
    for &item in &*tables.directory {
        let record = DirectoryPallet::from_wire(&item);
        let offset = cast::widen_u32_to_usize(record.name.byte_offset);
        let Some(name_input) = bytes.get(offset..) else { return Err(DecodeError::Malformed) };
        let (pallet_name, _) = wire::bytes(name_input).map_err(decode::malformed)?;
        names.add_hashed(pallet_name, record.name.name_hash).map_err(decode::malformed)?;
    }
    names.finish().map_err(decode::malformed)?;
    Ok((fill.constants, rest))
}

/// Checks that the outer call enum has one variant per pallet with calls, at the pallet's index
/// and name, each wrapping the pallet's call type, and that pallet indexes are distinct.
pub(crate) fn validate_call_mapping(
    bytes: &[u8],
    types: &CallTypes<'_>,
    pallets: &[[u8; table::DIRECTORY_PALLET_BYTES]],
    extrinsic: &ExtrinsicMetadata<'_>,
    call_ty: TypeId,
) -> Result<(), DecodeError> {
    if extrinsic.header.call_ty != call_ty {
        return Err(DecodeError::Malformed);
    }
    let variants = outer_call_variants(bytes, types, call_ty)?;
    let mut by_index = [NO_PALLET; wire::BYTE_VALUES];
    pallets_by_index(pallets, &mut by_index)?;
    let mut seen = [0_u32; SEEN_WORDS];
    for variant in &variants {
        let variant = variant.map_err(decode::malformed)?;
        let position = by_index.get(usize::from(variant.index)).copied().unwrap_or(NO_PALLET);
        if position == NO_PALLET {
            return Err(DecodeError::Malformed);
        }
        let Some(&record) = pallets.get(usize::from(position)) else {
            return Err(DecodeError::Malformed);
        };
        let pallet = DirectoryPallet::from_wire(&record);
        if storage_name_at(bytes, pallet.name.byte_offset)? != variant.name {
            return Err(DecodeError::Malformed);
        }
        validate_outer_call_variant(pallet.index, pallet.calls_ty, &variant)?;
        mark_seen_pallet(&mut seen, variant.index);
    }
    for &record in pallets {
        let pallet = DirectoryPallet::from_wire(&record);
        let Some(pallet_calls_ty) = pallet.calls_ty else { continue };
        if !pallet_seen(&seen, pallet.index) {
            return Err(DecodeError::Malformed);
        }
        let _: (TypeSummary, TypeOffset) = types.variant_summary(pallet_calls_ty)?;
    }
    Ok(())
}

/// Marks `index` as seen in the 256-bit pallet bit set.
fn mark_seen_pallet(seen: &mut [u32; SEEN_WORDS], index: u8) {
    if let Some(word) = seen.get_mut(usize::from(index / SEEN_WORD_BITS)) {
        *word |= 1_u32.wrapping_shl(u32::from(index % SEEN_WORD_BITS));
    }
}

/// Returns whether `index` is set in the 256-bit pallet bit set.
fn pallet_seen(seen: &[u32; SEEN_WORDS], index: u8) -> bool {
    seen.get(usize::from(index / SEEN_WORD_BITS))
        .is_some_and(|word| word.wrapping_shr(u32::from(index % SEEN_WORD_BITS)) & 1 != 0)
}

/// Returns the variants of the outer call enum `call_ty`.
fn outer_call_variants<'bytes>(
    bytes: &'bytes [u8],
    types: &CallTypes<'_>,
    call_ty: TypeId,
) -> Result<Counted<'bytes, Variant<'bytes>>, DecodeError> {
    let (summary, location) = types.variant_summary(call_ty)?;
    let start = cast::widen_u32_to_usize(location.definition_offset);
    let end = cast::widen_u32_to_usize(location.definition_end);
    let Some(definition) = bytes.get(start..end) else { return Err(DecodeError::Malformed) };
    let prefix = compact::byte_len(u128::from(summary.data0)).saturating_add(1);
    let Some(payload) = definition.get(prefix..) else { return Err(DecodeError::Malformed) };
    let Ok(type_count) = u32::try_from(types.offsets.len()) else {
        return Err(DecodeError::Malformed);
    };
    Ok(Counted::from_parts(summary.data0, payload, type_count))
}

/// Writes the directory position of the pallet at each pallet index into `by_index`, rejecting a
/// repeated index.
fn pallets_by_index(
    pallets: &[[u8; table::DIRECTORY_PALLET_BYTES]],
    by_index: &mut [u16; wire::BYTE_VALUES],
) -> Result<(), DecodeError> {
    for (position, &record) in pallets.iter().enumerate() {
        let narrowed = u16::try_from(position).map_err(rejected)?;
        let pallet_index = usize::from(DirectoryPallet::from_wire(&record).index);
        let Some(slot) = by_index.get_mut(pallet_index) else { return Err(DecodeError::Malformed) };
        if *slot != NO_PALLET {
            return Err(DecodeError::Malformed);
        }
        *slot = narrowed;
    }
    Ok(())
}

/// Checks that one variant of the outer call enum is at `pallet_index` and wraps `calls_ty` in
/// one unnamed field.
pub(crate) fn validate_outer_call_variant(
    pallet_index: u8,
    calls_ty: Option<TypeId>,
    variant: &Variant<'_>,
) -> Result<(), DecodeError> {
    if variant.index != pallet_index || variant.fields.len() != 1 {
        return Err(DecodeError::Malformed);
    }
    let Some(Ok(field)) = variant.fields.iter().next() else { return Err(DecodeError::Malformed) };
    let Some(calls_ty) = calls_ty else { return Err(DecodeError::Malformed) };
    if field.name.is_some() || field.ty != calls_ty {
        return Err(DecodeError::Malformed);
    }
    Ok(())
}

/// Writes the offset of each transaction extension, checks their identifiers are distinct and
/// every version's indexes, and orders the offsets as the extrinsic encodes them.
pub(crate) fn validate_transaction_extensions(
    bytes: &[u8],
    extrinsic: &ExtrinsicMetadata<'_>,
    names: &mut NameScratch<'_, '_>,
    offsets: &mut [[u8; table::EXTENSION_OFFSET_BYTES]],
) -> Result<(), DecodeError> {
    if cast::widen_u32_to_usize(extrinsic.extensions.len()) != offsets.len() {
        return Err(DecodeError::Malformed);
    }
    let mut extensions = extrinsic.extensions.iter();
    names.reset();
    for slot in offsets.iter_mut() {
        let offset = wire::offset_in(bytes, extensions.bytes()).map_err(decode::malformed)?;
        *slot = u32::try_from(offset).map_err(rejected)?.to_le_bytes();
        let Some(Ok(extension)) = extensions.next() else { return Err(DecodeError::Malformed) };
        names.add(extension.identifier).map_err(decode::malformed)?;
    }
    names.finish().map_err(decode::malformed)?;
    let ExtensionOrder::Indexed(versions) = extrinsic.extension_order else { return Ok(()) };
    let mut rest = versions.bytes;
    let words = names.words();
    let Some(seen) = words.get_mut(..offsets.len()) else { return Err(DecodeError::Malformed) };
    seen.fill([0; table::EXTENSION_OFFSET_BYTES]);
    for _ in 0..versions.count {
        let (version, after) = wire::byte(rest).map_err(decode::malformed)?;
        let (indexes, after) = extrinsic::decode_compact_indexes(after)?;
        rest = after;
        validate_extension_indexes(&indexes, seen, u32::from(version).saturating_add(1))?;
    }
    if !rest.is_empty() {
        return Err(DecodeError::Malformed);
    }
    // reason: the catalog is the first `offsets.len()` words, as long as `offsets`.
    for (catalog, &offset) in seen.iter_mut().zip(offsets.iter()) {
        *catalog = offset;
    }
    let Some(active) = versions.active_indexes else { return Ok(()) };
    // reason: the active indexes are distinct and below `offsets.len()`, so there are at most
    // as many as there are offsets.
    for (slot, catalog_index) in offsets.iter_mut().zip(active.iter()) {
        let catalog_index = cast::widen_u32_to_usize(catalog_index.map_err(decode::malformed)?);
        let Some(&offset) = seen.get(catalog_index) else { return Err(DecodeError::Malformed) };
        *slot = offset;
    }
    Ok(())
}

/// Requires `indexes` to name distinct extensions below `seen.len()`; `seen` is scratch stamped
/// with `stamp` (which must differ from every prior version's stamp and from zero).
pub(crate) fn validate_extension_indexes(
    indexes: &CompactIndexes<'_>,
    seen: &mut [[u8; table::EXTENSION_OFFSET_BYTES]],
    stamp: u32,
) -> Result<(), DecodeError> {
    let marker = stamp.to_le_bytes();
    for index in indexes.iter() {
        let index = cast::widen_u32_to_usize(index.map_err(decode::malformed)?);
        let Some(mark) = seen.get_mut(index) else { return Err(DecodeError::Malformed) };
        if *mark == marker {
            return Err(DecodeError::Malformed);
        }
        *mark = marker;
    }
    Ok(())
}

/// Decodes and validates runtime APIs, their methods and method parameter names during pass 2
/// without re-validating UTF-8 already checked in pass 1.
fn validate_runtime_apis_raw<'input>(
    input: &'input [u8],
    scope: Scope,
    names: &mut NameScratch<'_, '_>,
) -> Result<&'input [u8], DecodeError> {
    let (api_count, start) = wire::length(input).map_err(decode::malformed)?;
    let end = validate_runtime_api_entries(start, api_count, scope, names)?;
    Ok(end)
}

/// Validates runtime API names, method names, and parameter names for `api_count` APIs starting
/// at `start`, returning the slice immediately after them.
fn validate_runtime_api_entries<'bytes>(
    start: &'bytes [u8],
    api_count: u32,
    scope: Scope,
    names: &mut NameScratch<'_, '_>,
) -> Result<&'bytes [u8], DecodeError> {
    let mut rest = start;
    let mut any_methods = false;
    names.reset();
    for _ in 0..api_count {
        let (api_name, after_name) = wire::bytes(rest).map_err(decode::malformed)?;
        names.add(api_name).map_err(decode::malformed)?;
        let (method_count, mut after_methods) =
            wire::length(after_name).map_err(decode::malformed)?;
        if method_count != 0 {
            any_methods = true;
        }
        for _ in 0..method_count {
            after_methods = skip_runtime_api_method_unchecked(after_methods, scope)?;
        }
        rest = api::skip_api_tail_unchecked(after_methods, scope)?;
    }
    names.finish().map_err(decode::malformed)?;
    if !any_methods {
        return Ok(rest);
    }
    let mut scan = start;
    for _ in 0..api_count {
        let (_, after_name) = wire::bytes(scan).map_err(decode::malformed)?;
        let after_methods = validate_api_methods_unchecked(after_name, scope, names)?;
        scan = api::skip_api_tail_unchecked(after_methods, scope)?;
    }
    Ok(rest)
}

/// Checks distinct method names and per-method parameter names for one runtime API.
fn validate_api_methods_unchecked<'input>(
    input: &'input [u8],
    scope: Scope,
    names: &mut NameScratch<'_, '_>,
) -> Result<&'input [u8], DecodeError> {
    let (method_count, start) = wire::length(input).map_err(decode::malformed)?;
    let mut rest = start;
    let mut any_multi_param = false;
    names.reset();
    for _ in 0..method_count {
        let (method_name, after_name) = wire::bytes(rest).map_err(decode::malformed)?;
        names.add(method_name).map_err(decode::malformed)?;
        let (param_count, after_params) = skip_params_unchecked(after_name, scope.type_count)?;
        if param_count >= 2 {
            any_multi_param = true;
        }
        rest = skip_method_tail_unchecked(after_params, scope)?;
    }
    names.finish().map_err(decode::malformed)?;
    if !any_multi_param {
        return Ok(rest);
    }
    let mut scan = start;
    for _ in 0..method_count {
        let (_, after_name) = wire::bytes(scan).map_err(decode::malformed)?;
        let after_params = validate_params_unchecked(after_name, scope.type_count, names)?;
        scan = skip_method_tail_unchecked(after_params, scope)?;
    }
    Ok(rest)
}

/// Skips one runtime API method without re-validating UTF-8.
fn skip_runtime_api_method_unchecked(input: &[u8], scope: Scope) -> Result<&[u8], DecodeError> {
    let (_, after_name) = wire::bytes(input).map_err(decode::malformed)?;
    let (_, after_params) = skip_params_unchecked(after_name, scope.type_count)?;
    skip_method_tail_unchecked(after_params, scope)
}

/// Skips the output type, docs and deprecation of one runtime API method without re-validating UTF-8.
fn skip_method_tail_unchecked(input: &[u8], scope: Scope) -> Result<&[u8], DecodeError> {
    let (_, after_output) = wire::type_id(input, scope.type_count).map_err(decode::malformed)?;
    let after_docs = wire::skip_strings_unchecked(after_output).map_err(decode::malformed)?;
    pallet::skip_item_deprecation_unchecked(after_docs, scope.version)
}

/// Skips counted method parameters without re-validating UTF-8 and returns their count.
fn skip_params_unchecked(input: &[u8], type_count: u32) -> Result<(u32, &[u8]), DecodeError> {
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    for _ in 0..count {
        (_, rest) = wire::bytes(rest).map_err(decode::malformed)?;
        (_, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    }
    Ok((count, rest))
}

/// Checks that counted method parameters have distinct names without re-validating UTF-8.
fn validate_params_unchecked<'input>(
    input: &'input [u8],
    type_count: u32,
    names: &mut NameScratch<'_, '_>,
) -> Result<&'input [u8], DecodeError> {
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    if count < 2 {
        for _ in 0..count {
            (_, rest) = wire::bytes(rest).map_err(decode::malformed)?;
            (_, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
        }
        return Ok(rest);
    }
    names.reset();
    for _ in 0..count {
        let (param_name, after_name) = wire::bytes(rest).map_err(decode::malformed)?;
        let (_, after_ty) = wire::type_id(after_name, type_count).map_err(decode::malformed)?;
        names.add(param_name).map_err(decode::malformed)?;
        rest = after_ty;
    }
    names.finish().map_err(decode::malformed)?;
    Ok(rest)
}

/// Decodes and validates a pallet's view functions and their parameter names during pass 2 without
/// re-validating UTF-8 already checked in pass 1.
fn validate_view_functions_raw<'input>(
    input: &'input [u8],
    type_count: u32,
    names: &mut NameScratch<'_, '_>,
) -> Result<&'input [u8], DecodeError> {
    let (count, start) = wire::length(input).map_err(decode::malformed)?;
    validate_view_function_entries(start, count, type_count, names)
}

/// Validates `count` view functions starting at `start` without re-validating UTF-8.
fn validate_view_function_entries<'bytes>(
    start: &'bytes [u8],
    count: u32,
    type_count: u32,
    names: &mut NameScratch<'_, '_>,
) -> Result<&'bytes [u8], DecodeError> {
    let mut rest = start;
    let mut any_multi_param = false;
    names.reset();
    for _ in 0..count {
        let (_, after_id) = wire::take(rest, pallet::QUERY_ID_BYTES).map_err(decode::malformed)?;
        let (name, after_name) = wire::bytes(after_id).map_err(decode::malformed)?;
        names.add(name).map_err(decode::malformed)?;
        let (param_count, after_params) = skip_params_unchecked(after_name, type_count)?;
        if param_count >= 2 {
            any_multi_param = true;
        }
        let (_, after_output) =
            wire::type_id(after_params, type_count).map_err(decode::malformed)?;
        let after_docs = wire::skip_strings_unchecked(after_output).map_err(decode::malformed)?;
        rest = pallet::skip_item_deprecation_unchecked(after_docs, Version::V16)?;
    }
    names.finish().map_err(decode::malformed)?;
    if !any_multi_param {
        return Ok(rest);
    }
    let mut scan = start;
    for _ in 0..count {
        let (_, after_id) = wire::take(scan, pallet::QUERY_ID_BYTES).map_err(decode::malformed)?;
        let (_, after_name) = wire::bytes(after_id).map_err(decode::malformed)?;
        let after_params = validate_params_unchecked(after_name, type_count, names)?;
        let (_, after_output) =
            wire::type_id(after_params, type_count).map_err(decode::malformed)?;
        let after_docs = wire::skip_strings_unchecked(after_output).map_err(decode::malformed)?;
        scan = pallet::skip_item_deprecation_unchecked(after_docs, Version::V16)?;
    }
    Ok(rest)
}

/// Decodes and validates custom value keys in a single pass without re-validating UTF-8.
fn validate_custom_values_raw<'input>(
    input: &'input [u8],
    type_count: u32,
    names: &mut NameScratch<'_, '_>,
) -> Result<&'input [u8], DecodeError> {
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    names.reset();
    for _ in 0..count {
        let (key, after_key) = wire::bytes(rest).map_err(decode::malformed)?;
        let (_, after_ty) = wire::type_id(after_key, type_count).map_err(decode::malformed)?;
        let (_, after_value) = wire::bytes(after_ty).map_err(decode::malformed)?;
        names.add(key).map_err(decode::malformed)?;
        rest = after_value;
    }
    names.finish().map_err(decode::malformed)?;
    Ok(rest)
}

/// Sorts the storage entries of one pallet by `(name_hash, byte_offset)` and rejects a repeated
/// name in O(N log N) worst-case time even under full hash collisions.
fn sort_storage_names(
    bytes: &[u8],
    entries: &mut [[u8; table::NAME_OFFSET_BYTES]],
) -> Result<(), DecodeError> {
    name::heap_sort(entries, NameOffset::sort_key);
    let mut start: usize = 0;
    // Bound: each pass advances `start` by at least 1 until `entries.len()`.
    while let Some(&first) = entries.get(start) {
        let run_hash = NameOffset::from_wire(first).name_hash;
        let mut end = start.saturating_add(1);
        // Bound: each pass advances `end` by 1 until `entries.len()`.
        while entries
            .get(end)
            .is_some_and(|&record| NameOffset::from_wire(record).name_hash == run_hash)
        {
            end = end.saturating_add(1);
        }
        if end.saturating_sub(start) < 2 {
            start = end;
            continue;
        }
        let Some(run) = entries.get_mut(start..end) else { return Err(DecodeError::Malformed) };
        name::heap_sort_by(run, |left, right| {
            let left_name = storage_name_at(bytes, NameOffset::from_wire(left).byte_offset)?;
            let right_name = storage_name_at(bytes, NameOffset::from_wire(right).byte_offset)?;
            Ok(left_name.cmp(right_name))
        })?;
        for &[left, right] in run.array_windows::<2>() {
            if storage_name_at(bytes, NameOffset::from_wire(left).byte_offset)?
                == storage_name_at(bytes, NameOffset::from_wire(right).byte_offset)?
            {
                return Err(DecodeError::Malformed);
            }
        }
        name::heap_sort(run, |record| u64::from(NameOffset::from_wire(record).byte_offset));
        start = end;
    }
    Ok(())
}

/// Returns the name of the storage entry at `offset`.
pub(crate) fn storage_name_at(bytes: &[u8], offset: u32) -> Result<&[u8], DecodeError> {
    let offset = cast::widen_u32_to_usize(offset);
    if offset >= bytes.len() {
        return Err(DecodeError::Malformed);
    }
    let Some(input) = bytes.get(offset..) else { return Err(DecodeError::Malformed) };
    Ok(wire::text(input).map_err(decode::malformed)?.0)
}

/// Writes `record` at `index` of `table`.
fn put<const N: usize>(
    record: [u8; N],
    index: usize,
    table: &mut [[u8; N]],
) -> Result<(), DecodeError> {
    let Some(slot) = table.get_mut(index) else { return Err(DecodeError::Malformed) };
    *slot = record;
    Ok(())
}

/// Maps a count or offset beyond 32 bits to malformed metadata.
fn rejected<T>(_: T) -> DecodeError {
    DecodeError::Malformed
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;
    use crate::decode::api::{CustomValueMetadata, RuntimeApi};
    use crate::decode::pallet::{MethodParam, StorageEntry, ViewFunction};
    use crate::registry::sequence::Element as _;

    fn validate_runtime_apis<'bytes>(
        apis: &Counted<'bytes, RuntimeApi<'bytes>>,
        names: &mut NameScratch<'_, '_>,
    ) -> Result<(), DecodeError> {
        let _: &[u8] =
            validate_runtime_api_entries(apis.bytes(), apis.len(), apis.context(), names)?;
        Ok(())
    }

    fn validate_method_params<'bytes>(
        params: &Counted<'bytes, MethodParam<'bytes>>,
        names: &mut NameScratch<'_, '_>,
    ) -> Result<(), DecodeError> {
        names.reset();
        let mut rest = params.bytes();
        for _ in 0..params.len() {
            let (param_name, after_name) = wire::bytes(rest).map_err(decode::malformed)?;
            let (_, after_ty) =
                wire::type_id(after_name, params.context()).map_err(decode::malformed)?;
            names.add(param_name).map_err(decode::malformed)?;
            rest = after_ty;
        }
        names.finish().map_err(decode::malformed)
    }

    fn validate_view_functions<'bytes>(
        views: &Counted<'bytes, ViewFunction<'bytes>>,
        names: &mut NameScratch<'_, '_>,
    ) -> Result<(), DecodeError> {
        let _: &[u8] =
            validate_view_function_entries(views.bytes(), views.len(), views.context(), names)?;
        Ok(())
    }

    fn validate_custom_values<'bytes>(
        custom: &Counted<'bytes, CustomValueMetadata<'bytes>>,
        names: &mut NameScratch<'_, '_>,
    ) -> Result<(), DecodeError> {
        names.reset();
        let mut rest = custom.bytes();
        for _ in 0..custom.len() {
            let (key, after_key) = wire::bytes(rest).map_err(decode::malformed)?;
            let (_, after_ty) =
                wire::type_id(after_key, custom.context()).map_err(decode::malformed)?;
            let (_, after_value) = wire::bytes(after_ty).map_err(decode::malformed)?;
            names.add(key).map_err(decode::malformed)?;
            rest = after_value;
        }
        names.finish().map_err(decode::malformed)
    }

    /// Appends one synthetic view function encoding to `output`.
    fn push_view(output: &mut Vec<u8>, name: &[u8], params: &[&[u8]]) {
        output.extend_from_slice(&[0_u8; 32]);
        output.push(u8::try_from(name.len() << 2_usize).unwrap());
        output.extend_from_slice(name);
        output.push(u8::try_from(params.len() << 2_usize).unwrap());
        for param in params {
            output.push(u8::try_from(param.len() << 2_usize).unwrap());
            output.extend_from_slice(param);
            output.push(0);
        }
        output.push(0);
        output.push(0);
        output.push(0);
    }

    /// A V15 pallet `P` with storage entry `S` and constant `K`, at index 7.
    const V15_PALLET: [u8; 29] = [
        4, 80, 1, 4, 80, 4, 4, 83, 1, 0, 0, 4, 42, 0, 1, 0, 1, 0, 4, 4, 75, 0, 4, 42, 0, 1, 0, 7, 0,
    ];

    /// The V16 form of [`V15_PALLET`].
    const V16_PALLET: [u8; 37] = [
        4, 80, 1, 4, 80, 4, 4, 83, 1, 0, 0, 4, 42, 0, 1, 1, 0, 0, 1, 0, 0, 4, 4, 75, 0, 4, 42, 0,
        1, 1, 0, 0, 0, 0, 7, 0, 1,
    ];

    /// A V15 pallet with the storage entries `S` and `T`.
    const TWO_ENTRIES: [u8; 26] =
        [4, 80, 1, 4, 80, 8, 4, 83, 1, 0, 0, 0, 0, 4, 84, 1, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0];

    /// [`TWO_ENTRIES`] with both entries named `S`.
    const REPEATED_ENTRIES: [u8; 26] =
        [4, 80, 1, 4, 80, 8, 4, 83, 1, 0, 0, 0, 0, 4, 83, 1, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0];

    /// Two V15 pallets both named `P`.
    const REPEATED_PALLETS: [u8; 18] = [4, 80, 0, 0, 0, 0, 0, 7, 0, 4, 80, 0, 0, 0, 0, 0, 8, 0];

    /// Runtime APIs `A` with method `m` of parameters `x` and `y`, and method `n`; and `B`.
    const APIS: [u8; 25] = [
        8, 4, b'A', 8, 4, b'm', 8, 4, b'x', 0, 4, b'y', 0, 0, 0, 4, b'n', 0, 0, 0, 0, 4, b'B', 0, 0,
    ];

    /// One outer call variant: its index, its encoded fields and the pallet's call type.
    struct OuterCase {
        index: u8,
        fields: &'static [u8],
        calls_ty: Option<TypeId>,
    }

    /// Extrinsic metadata and the extension offsets it orders.
    struct ExtensionCase {
        version: Version,
        encoded: &'static [u8],
        offsets: [u32; 2],
    }

    fn compact_into(value: u32, output: &mut [u8]) -> usize {
        compact::encode_into(u128::from(value), output).unwrap()
    }

    fn validate_apis(encoded: &[u8]) -> Result<(), DecodeError> {
        let scope = Scope { version: Version::V15, type_count: 1 };
        let (apis, _) = Counted::<RuntimeApi<'_>>::decode(encoded, scope)?;
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 2];
        let mut names = NameScratch::new(encoded, &mut refs);
        validate_runtime_apis(&apis, &mut names)
    }

    fn with_byte(at: usize, byte: u8) -> [u8; 25] {
        let mut changed = APIS;
        changed[at] = byte;
        changed
    }

    fn outer_variant(case: &OuterCase) -> Variant<'static> {
        let (fields, _) = field::decode_fields(case.fields, 3, None).unwrap();
        Variant { index: case.index, name: b"System", fields }
    }

    fn fill_pallets<'bytes>(
        encoded: &'bytes [u8],
        scope: Scope,
        directory: &mut [[u8; table::DIRECTORY_PALLET_BYTES]],
        storage_offsets: &mut [[u8; table::NAME_OFFSET_BYTES]],
    ) -> Result<(PalletConstants<'bytes>, &'bytes [u8]), DecodeError> {
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 2];
        let mut names = NameScratch::new(encoded, &mut refs);
        let mut tables = PalletTables { directory, storage_offsets };
        pallets(encoded, encoded, scope, &mut names, &mut tables)
    }

    fn validate_custom(encoded: &[u8]) -> Result<(), DecodeError> {
        let (custom, _) = Counted::<CustomValueMetadata<'_>>::decode(encoded, 1)?;
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 2];
        let mut names = NameScratch::new(encoded, &mut refs);
        validate_custom_values(&custom, &mut names)
    }

    fn extension_offsets(
        case: &ExtensionCase,
        offsets: &mut [[u8; table::EXTENSION_OFFSET_BYTES]],
    ) -> Result<(), DecodeError> {
        let (extrinsic, _) = extrinsic::decode(case.encoded, 4, case.version)?;
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 2];
        let mut names = NameScratch::new(case.encoded, &mut refs);
        validate_transaction_extensions(case.encoded, &extrinsic, &mut names, offsets)
    }

    #[test]
    fn validate_extension_indexes_checks_every_transaction_extension_version() {
        let (versions, rest) =
            extrinsic::decode_extension_versions(&[8, 0, 4, 4, 1, 4, 0]).unwrap();
        assert_eq!(rest, &[]);
        let mut seen = [[0_u8; table::EXTENSION_OFFSET_BYTES]; 1];
        let (first_version, first) = wire::byte(versions.bytes).unwrap();
        let (first_indexes, after_first) = extrinsic::decode_compact_indexes(first).unwrap();
        assert_eq!(
            validate_extension_indexes(
                &first_indexes,
                &mut seen,
                u32::from(first_version).saturating_add(1),
            ),
            Err(DecodeError::Malformed)
        );
        let (second_version, second) = wire::byte(after_first).unwrap();
        let (second_indexes, after_second) = extrinsic::decode_compact_indexes(second).unwrap();
        assert_eq!(after_second, &[]);
        assert_eq!(
            validate_extension_indexes(
                &second_indexes,
                &mut seen,
                u32::from(second_version).saturating_add(1),
            ),
            Ok(())
        );
    }

    #[test]
    fn validate_extension_indexes_keeps_u32_bounds_and_rejects_duplicates() {
        let mut seen = [[0_u8; table::EXTENSION_OFFSET_BYTES]; 258];
        let cases: [&[u32]; 4] = [&[0, 256, 257], &[0, 256, 0], &[256, 256], &[258]];
        for (case, indexes) in cases.into_iter().enumerate() {
            let mut encoded = [0_u8; 32];
            let mut len = compact_into(u32::try_from(indexes.len()).unwrap(), &mut encoded);
            for &index in indexes {
                len = len.checked_add(compact_into(index, &mut encoded[len..])).unwrap();
            }
            let (sequence, rest) = extrinsic::decode_compact_indexes(&encoded[..len]).unwrap();
            assert_eq!(rest, &[]);
            let expected = if case == 0 { Ok(()) } else { Err(DecodeError::Malformed) };
            let stamp = u32::try_from(case).unwrap().saturating_add(1);
            assert_eq!(validate_extension_indexes(&sequence, &mut seen, stamp), expected);
        }
    }

    #[test]
    fn validate_method_params_rejects_duplicate_names() {
        let encoded = [4_u8, b'x', 0, 4, b'x', 0];
        let params = Counted::<MethodParam<'_>>::from_parts(2, &encoded, 1);
        let mut short_refs = [[0_u8; name::NAME_REF_BYTES]; 1];
        let mut short = NameScratch::new(&encoded, &mut short_refs);
        assert_eq!(validate_method_params(&params, &mut short), Err(DecodeError::Malformed));
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 2];
        let mut names = NameScratch::new(&encoded, &mut refs);
        assert_eq!(validate_method_params(&params, &mut names), Err(DecodeError::Malformed));
    }

    #[test]
    fn validate_runtime_apis_accepts_distinct_names_and_rejects_a_repeat_in_any_scope() {
        assert_eq!(validate_apis(&APIS), Ok(()));
        for (at, byte) in [(11, b'x'), (16, b'm'), (22, b'A')] {
            assert_eq!(validate_apis(&with_byte(at, byte)), Err(DecodeError::Malformed));
        }
    }

    #[test]
    fn validate_outer_call_variant_requires_one_unnamed_field_of_the_pallet_call_type() {
        let calls_ty = Some(TypeId::new(1));
        let unnamed: &[u8] = &[4, 0, 4, 0, 0];
        let accepted = OuterCase { index: 0, fields: unnamed, calls_ty };
        assert_eq!(validate_outer_call_variant(0, calls_ty, &outer_variant(&accepted)), Ok(()));
        let rejected = [
            OuterCase { index: 1, fields: unnamed, calls_ty },
            OuterCase { index: 0, fields: &[0], calls_ty },
            OuterCase { index: 0, fields: &[4, 1, 4, b'x', 4, 0, 0], calls_ty },
            OuterCase { index: 0, fields: &[4, 0, 8, 0, 0], calls_ty },
            OuterCase { index: 0, fields: &[8, 0, 4, 0, 0, 0, 4, 0, 0], calls_ty },
            OuterCase { index: 0, fields: unnamed, calls_ty: None },
        ];
        for case in &rejected {
            assert_eq!(
                validate_outer_call_variant(0, case.calls_ty, &outer_variant(case)),
                Err(DecodeError::Malformed)
            );
        }
    }

    #[test]
    fn pallets_writes_the_directory_boundaries_of_v15_and_v16_pallets() {
        let cases: [(Version, &[u8]); 2] =
            [(Version::V15, &V15_PALLET), (Version::V16, &V16_PALLET)];
        for (version, encoded) in cases {
            let scope = Scope { version, type_count: 1 };
            let (decoded, _) = pallet::Pallet::decode(encoded, scope).unwrap();
            let entry = decoded.storage.unwrap().entries.iter().next().unwrap().unwrap();
            let mut directory = [[0_u8; table::DIRECTORY_PALLET_BYTES]; 1];
            let mut storage = [[0_u8; table::NAME_OFFSET_BYTES]; 1];
            let (constants, rest) =
                fill_pallets(encoded, scope, &mut directory, &mut storage).unwrap();
            assert_eq!(rest, &[]);
            assert_eq!(constants, PalletConstants { version: None, ss58_prefix: None });
            let [record] = directory.each_ref().map(DirectoryPallet::from_wire);
            assert_eq!(record.storage_end, 1);
            assert_eq!(record.index, 7);
            assert_eq!(record.calls_ty, decoded.calls_ty);
            let [offset] = storage.map(NameOffset::from_wire);
            let entry_input = &encoded[usize::try_from(offset.byte_offset).unwrap()..];
            assert_eq!(StorageEntry::decode(entry_input, scope).unwrap().0, entry);
            let mut too_many = [[0_u8; table::NAME_OFFSET_BYTES]; 2];
            assert_eq!(
                fill_pallets(encoded, scope, &mut directory, &mut too_many),
                Err(DecodeError::Malformed)
            );
        }
    }

    #[test]
    fn pallets_rejects_a_repeated_storage_or_pallet_name() {
        let scope = Scope { version: Version::V15, type_count: 1 };
        let mut directory = [[0_u8; table::DIRECTORY_PALLET_BYTES]; 1];
        let mut storage = [[0_u8; table::NAME_OFFSET_BYTES]; 2];
        let (_, rest) = fill_pallets(&TWO_ENTRIES, scope, &mut directory, &mut storage).unwrap();
        assert_eq!(rest, &[]);
        assert_eq!(
            fill_pallets(&REPEATED_ENTRIES, scope, &mut directory, &mut storage),
            Err(DecodeError::Malformed)
        );
        let mut two = [[0_u8; table::DIRECTORY_PALLET_BYTES]; 2];
        assert_eq!(
            fill_pallets(&REPEATED_PALLETS, scope, &mut two, &mut []),
            Err(DecodeError::Malformed)
        );
    }

    #[test]
    fn validate_custom_values_requires_distinct_keys() {
        assert_eq!(validate_custom(&[4, 4, b'k', 0, 4, 0xFF]), Ok(()));
        assert_eq!(
            validate_custom(&[8, 4, b'k', 0, 4, 0xFF, 4, b'k', 0, 0]),
            Err(DecodeError::Malformed)
        );
    }

    #[test]
    fn validate_transaction_extensions_orders_offsets_by_declaration_or_authenticated_index() {
        let cases = [
            ExtensionCase {
                version: Version::V15,
                encoded: &[4, 0, 4, 8, 12, 8, 4, b'A', 4, 0, 4, b'B', 8, 0],
                offsets: [6, 10],
            },
            ExtensionCase {
                version: Version::V16,
                encoded: &[4, 4, 0, 4, 8, 4, 0, 8, 4, 0, 8, 4, b'A', 4, 0, 4, b'B', 8, 0],
                offsets: [15, 11],
            },
        ];
        for case in &cases {
            let mut offsets = [[0_u8; table::EXTENSION_OFFSET_BYTES]; 2];
            assert_eq!(extension_offsets(case, &mut offsets), Ok(()));
            assert_eq!(offsets.map(u32::from_le_bytes), case.offsets);
            let mut short = [[0_u8; table::EXTENSION_OFFSET_BYTES]; 1];
            assert_eq!(extension_offsets(case, &mut short), Err(DecodeError::Malformed));
        }
        let repeated = ExtensionCase {
            version: Version::V15,
            encoded: &[4, 0, 4, 8, 12, 8, 4, b'A', 4, 0, 4, b'A', 8, 0],
            offsets: [6, 10],
        };
        let mut offsets = [[0_u8; table::EXTENSION_OFFSET_BYTES]; 2];
        assert_eq!(extension_offsets(&repeated, &mut offsets), Err(DecodeError::Malformed));
    }

    #[test]
    fn validate_view_functions_rejects_duplicate_function_and_parameter_names() {
        // Distinct names and parameters pass.
        let mut distinct = alloc::vec![8_u8]; // 2 view functions
        push_view(&mut distinct, b"alpha", &[b"x", b"y"]);
        push_view(&mut distinct, b"beta", &[b"x"]);
        let (views, rest) = Counted::<ViewFunction<'_>>::decode(&distinct, 1).unwrap();
        assert_eq!(rest, &[]);
        let mut words = [[0_u8; name::NAME_REF_BYTES]; 4];
        let mut names = NameScratch::new(&distinct, &mut words);
        assert_eq!(validate_view_functions(&views, &mut names), Ok(()));

        // Duplicate view function name fails.
        let mut dup_fn = alloc::vec![8_u8];
        push_view(&mut dup_fn, b"alpha", &[b"x"]);
        push_view(&mut dup_fn, b"alpha", &[b"y"]);
        let (dup_fn_views, _) = Counted::<ViewFunction<'_>>::decode(&dup_fn, 1).unwrap();
        let mut dup_fn_names = NameScratch::new(&dup_fn, &mut words);
        assert_eq!(
            validate_view_functions(&dup_fn_views, &mut dup_fn_names),
            Err(DecodeError::Malformed)
        );

        // Duplicate parameter name within one view function fails.
        let mut dup_param = alloc::vec![4_u8];
        push_view(&mut dup_param, b"alpha", &[b"x", b"x"]);
        let (dup_param_views, _) = Counted::<ViewFunction<'_>>::decode(&dup_param, 1).unwrap();
        let mut dup_param_names = NameScratch::new(&dup_param, &mut words);
        assert_eq!(
            validate_view_functions(&dup_param_views, &mut dup_param_names),
            Err(DecodeError::Malformed)
        );
    }
}
