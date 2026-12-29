//! Synthetic metadata: the pinned metadata with types, storage entries or call pallets added,
//! portable type definitions in their wire form, and a registry of such types alone.

use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::{DecodeError, OpenError, QueryError, census};
use bittensor_metadata::registry::variant::Variants;
use bittensor_metadata::registry::{PortableType, Primitive, TypeDef, TypeId, TypeKind, portable};
use bittensor_metadata::value::Resolver;
use bittensor_scale::compact;

/// Bytes of the metadata magic and version ahead of the type registry.
pub(crate) const HEADER_BYTES: usize = 5;

/// The malformed-metadata error of a rejected open.
pub(crate) const MALFORMED: OpenError = OpenError::MalformedMetadata(DecodeError::Malformed);

/// One field of a composite or variant: its name, if any, and its type.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WireField<'name> {
    /// The field's name.
    pub name: Option<&'name [u8]>,
    /// The field's type.
    pub ty: u32,
}

impl WireField<'_> {
    /// An unnamed field of type `ty`.
    pub(crate) const fn unnamed(ty: u32) -> Self {
        Self { name: None, ty }
    }
}

/// One variant of an enum: its name, its index and its fields.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WireVariant<'spec> {
    /// The variant's name.
    pub name: &'spec [u8],
    /// The variant's index.
    pub index: u8,
    /// The variant's fields.
    pub fields: &'spec [WireField<'spec>],
}

/// Where the type registry lies in a metadata blob.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RegistryExtent {
    /// Number of types.
    pub type_count: u32,
    /// Offset of the first type.
    pub types_at: usize,
    /// Offset of the first byte after the last type, where the pallets begin.
    pub pallets_at: usize,
}

/// A registry of the types given, each encoded whole, without precomputed facts.
pub(crate) struct Registry {
    /// The encoded types by id.
    types: Vec<(u32, Vec<u8>)>,
    /// The bound on type ids that wire fields carry.
    type_count: u32,
}

impl Registry {
    /// A registry of `types`, each an id and a path and definition encoded by
    /// [`portable_type`].
    pub(crate) fn new(types: Vec<(u32, Vec<u8>)>) -> Self {
        let type_count = types.iter().map(|&(id, _)| id.checked_add(1).unwrap()).max().unwrap_or(0);
        Self { types, type_count }
    }
}

impl<'bytes> Resolver<'bytes> for &'bytes Registry {
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        let Some((_, encoded)) = self.types.iter().find(|(candidate, _)| *candidate == id.get())
        else {
            return Err(QueryError::UnknownType);
        };
        let Ok((resolved, _)) = portable::decode_portable_type(encoded, self.type_count) else {
            return Err(QueryError::Malformed);
        };
        Ok(resolved)
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        Ok(self.portable_type(id)?.type_def)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        &[]
    }
}

/// The registry's type count and the offsets of its first two types.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FirstTypes {
    /// Number of types.
    pub type_count: u32,
    /// Offset of the first type.
    pub first: usize,
    /// Offset of the second type.
    pub second: usize,
}

/// Returns the type id `index`.
pub(crate) const fn id(index: u32) -> TypeId {
    TypeId::new(index)
}

/// Opens `bytes` in a workspace of the exact size it needs.
pub(crate) fn opens(bytes: &[u8]) -> Result<(), OpenError> {
    let mut work = workspace(bytes);
    Metadata::init(bytes, &mut work).map(|_| ())
}

/// Writes `new` over the bytes of `bytes` at `offset`.
pub(crate) fn overwrite(new: &[u8], offset: usize, bytes: &mut [u8]) {
    let target = &mut bytes[offset..offset.checked_add(new.len()).unwrap()];
    // reason: `target` was cut to the length of `new` just above.
    for (slot, &byte) in target.iter_mut().zip(new) {
        *slot = byte;
    }
}

/// Returns a workspace of the exact size `bytes` needs.
pub(crate) fn workspace(bytes: &[u8]) -> Vec<u8> {
    vec![0_u8; census::workspace_len(bytes).unwrap()]
}

/// Appends the compact `value`.
pub(crate) fn push_compact(value: u128, output: &mut Vec<u8>) {
    let mut encoded = [0_u8; 17];
    let len = compact::encode_into(value, &mut encoded).unwrap();
    output.extend_from_slice(&encoded[..len]);
}

/// Appends `bytes` with their length.
pub(crate) fn push_bytes(bytes: &[u8], output: &mut Vec<u8>) {
    push_compact(u128::try_from(bytes.len()).unwrap(), output);
    output.extend_from_slice(bytes);
}

/// Returns the compact `value`.
pub(crate) fn compact_of(value: u32) -> Vec<u8> {
    let mut output = Vec::new();
    push_compact(u128::from(value), &mut output);
    output
}

/// Returns the offset of `part` within `whole`, which must contain it.
pub(crate) fn offset_of(whole: &[u8], part: &[u8]) -> usize {
    part.as_ptr().addr().checked_sub(whole.as_ptr().addr()).unwrap()
}

/// Returns the wire form of a list of fields.
fn fields(specs: &[WireField<'_>]) -> Vec<u8> {
    let mut output = Vec::new();
    push_compact(u128::try_from(specs.len()).unwrap(), &mut output);
    for &WireField { name, ty } in specs {
        match name {
            Some(text) => {
                output.push(1);
                push_bytes(text, &mut output);
            }
            None => output.push(0),
        }
        push_compact(u128::from(ty), &mut output);
        output.extend_from_slice(&[0, 0]);
    }
    output
}

/// Returns the wire tag of a definition kind.
fn tag(kind: TypeKind) -> u8 {
    (0..=u8::MAX).find(|&index| TypeKind::try_from_index(index) == Some(kind)).unwrap()
}

/// A composite definition.
pub(crate) fn composite(specs: &[WireField<'_>]) -> Vec<u8> {
    let mut output = vec![tag(TypeKind::Composite)];
    output.extend(fields(specs));
    output
}

/// An enum definition.
pub(crate) fn variant(specs: &[WireVariant<'_>]) -> Vec<u8> {
    let mut output = vec![tag(TypeKind::Variant)];
    push_compact(u128::try_from(specs.len()).unwrap(), &mut output);
    for spec in specs {
        push_bytes(spec.name, &mut output);
        output.extend(fields(spec.fields));
        output.extend_from_slice(&[spec.index, 0]);
    }
    output
}

/// A sequence definition.
pub(crate) fn sequence(element: u32) -> Vec<u8> {
    let mut output = vec![tag(TypeKind::Sequence)];
    push_compact(u128::from(element), &mut output);
    output
}

/// An array definition.
pub(crate) fn array(len: u32, element: u32) -> Vec<u8> {
    let mut output = vec![tag(TypeKind::Array)];
    output.extend_from_slice(&len.to_le_bytes());
    push_compact(u128::from(element), &mut output);
    output
}

/// A tuple definition.
pub(crate) fn tuple(items: &[u32]) -> Vec<u8> {
    let mut output = vec![tag(TypeKind::Tuple)];
    push_compact(u128::try_from(items.len()).unwrap(), &mut output);
    for &item in items {
        push_compact(u128::from(item), &mut output);
    }
    output
}

/// A primitive definition.
pub(crate) fn primitive(kind: Primitive) -> Vec<u8> {
    let index =
        (0..=u8::MAX).find(|&index| Primitive::try_from_index(index) == Some(kind)).unwrap();
    vec![tag(TypeKind::Primitive), index]
}

/// A compact definition.
pub(crate) fn compact_def(inner: u32) -> Vec<u8> {
    let mut output = vec![tag(TypeKind::Compact)];
    push_compact(u128::from(inner), &mut output);
    output
}

/// A bit-sequence definition.
pub(crate) fn bit_sequence(store: u32, order: u32) -> Vec<u8> {
    let mut output = vec![tag(TypeKind::BitSequence)];
    push_compact(u128::from(store), &mut output);
    push_compact(u128::from(order), &mut output);
    output
}

/// A whole portable type: its id, path, no parameters, the definition and no documentation.
pub(crate) fn portable_type(id: u32, path: &[&[u8]], definition: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    push_compact(u128::from(id), &mut output);
    push_compact(u128::try_from(path.len()).unwrap(), &mut output);
    for segment in path {
        push_bytes(segment, &mut output);
    }
    output.push(0);
    output.extend_from_slice(definition);
    output.push(0);
    output
}

/// Returns the pinned registry's type count and the offsets of its first two types.
pub(crate) fn first_types() -> FirstTypes {
    let (type_count, rest) =
        compact::decode::<u32>(&subtensor_metadata::METADATA[HEADER_BYTES..]).unwrap();
    let first = offset_of(subtensor_metadata::METADATA, rest);
    let (_, after) = portable::decode_portable_type(rest, type_count).unwrap();
    FirstTypes { type_count, first, second: offset_of(subtensor_metadata::METADATA, after) }
}

/// Returns the workspace counts of `bytes`.
pub(crate) fn counts(bytes: &[u8]) -> census::WorkspaceCounts {
    census::count_workspace(bytes, &mut []).unwrap()
}

/// Returns where the type registry of `bytes` lies.
pub(crate) fn registry_extent(bytes: &[u8]) -> RegistryExtent {
    let after_header = &bytes[HEADER_BYTES..];
    let (type_count, mut rest) = compact::decode::<u32>(after_header).unwrap();
    let types_at = offset_of(bytes, rest);
    for _ in 0..type_count {
        (_, rest) = portable::decode_portable_type(rest, type_count).unwrap();
    }
    RegistryExtent { type_count, types_at, pallets_at: offset_of(bytes, rest) }
}

/// Returns the pinned metadata with `definitions` added as types after the last; with
/// `extension_root`, the first transaction extension's type becomes the added type of that
/// index.
pub(crate) fn with_added_types(definitions: &[Vec<u8>], extension_root: Option<usize>) -> Vec<u8> {
    let extent = registry_extent(subtensor_metadata::METADATA);
    let count = extent.type_count;
    let added = u32::try_from(definitions.len()).unwrap();
    let mut output = Vec::from(&subtensor_metadata::METADATA[..HEADER_BYTES]);
    push_compact(u128::from(count.checked_add(added).unwrap()), &mut output);
    output.extend_from_slice(&subtensor_metadata::METADATA[extent.types_at..extent.pallets_at]);
    for (index, definition) in (0_u32..).zip(definitions) {
        output.extend(portable_type(count.checked_add(index).unwrap(), &[], definition));
    }
    output.extend_from_slice(&subtensor_metadata::METADATA[extent.pallets_at..]);
    if let Some(index) = extension_root {
        let mut work = workspace(subtensor_metadata::METADATA);
        let source = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let mut extensions = source.transaction_extension_cursor().unwrap();
        let first = extensions.next(&source).unwrap().unwrap();
        let identifier_end = offset_of(subtensor_metadata::METADATA, first.identifier)
            .checked_add(first.identifier.len())
            .unwrap();
        let grown = output.len().checked_sub(subtensor_metadata::METADATA.len()).unwrap();
        let root = count.checked_add(u32::try_from(index).unwrap()).unwrap();
        let shifted = identifier_end.checked_add(grown).unwrap();
        replace_compact_at(first.ty.get(), root, shifted, &mut output);
    }
    output
}

/// Replaces the compact `current` at `offset` with `replacement` of the same length.
pub(crate) fn replace_compact_at(current: u32, replacement: u32, offset: usize, bytes: &mut [u8]) {
    let old = compact_of(current);
    let new = compact_of(replacement);
    assert_eq!(old.len(), new.len());
    assert_eq!(&bytes[offset..offset.checked_add(old.len()).unwrap()], &old[..]);
    overwrite(&new, offset, bytes);
}

/// Returns the pinned metadata with `extra` plain storage entries `Zz000000`, `Zz000001` and so
/// on added after the last entry of `System`.
pub(crate) fn with_extra_system_storage(extra: usize) -> Vec<u8> {
    let mut work = workspace(subtensor_metadata::METADATA);
    let source = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let account = source.storage_entry_by_name(b"System", b"Account").unwrap().unwrap();
    let count_at = offset_of(subtensor_metadata::METADATA, account.prefix)
        .checked_add(account.prefix.len())
        .unwrap();
    let (count, rest) = compact::decode::<u32>(&subtensor_metadata::METADATA[count_at..]).unwrap();
    let entries_at = offset_of(subtensor_metadata::METADATA, rest);
    let mut output = Vec::from(&subtensor_metadata::METADATA[..count_at]);
    let total = usize::try_from(count).unwrap().checked_add(extra).unwrap();
    push_compact(u128::try_from(total).unwrap(), &mut output);
    for index in 0..extra {
        push_bytes(format!("Zz{index:06}").as_bytes(), &mut output);
        output.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    }
    output.extend_from_slice(&subtensor_metadata::METADATA[entries_at..]);
    output
}

/// Returns the pinned metadata with `extra` pallets `ExtraCalls<index>` added at unused
/// indexes, each with the calls of `AdminUtils` and an outer call variant of its own.
pub(crate) fn with_shared_call_pallets(extra: usize) -> Vec<u8> {
    let mut work = workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let TypeDef::Variant(outer) = base.resolve_definition(base.call_ty()).unwrap() else {
        panic!("the outer call is an enum");
    };
    let outer = match outer {
        Variants::Wire(wire) => wire,
        Variants::Indexed(indexed) => indexed.wire(),
        Variants::Proof(_) => panic!("the outer call is a registry enum"),
    };
    let admin = base.variant_by_name(base.call_ty(), b"AdminUtils").unwrap().unwrap();
    let admin_ty = admin.fields.iter().next().unwrap().unwrap().ty.get();
    let ids: Vec<u8> = (0..=u8::MAX)
        .filter(|&index| base.pallet_name(index).unwrap().is_none())
        .take(extra)
        .collect();
    assert_eq!(ids.len(), extra);
    let pallets_at = registry_extent(subtensor_metadata::METADATA).pallets_at;
    let (pallet_count, pallets_rest) =
        compact::decode::<u32>(&subtensor_metadata::METADATA[pallets_at..]).unwrap();
    let pallet_bytes_at = offset_of(subtensor_metadata::METADATA, pallets_rest);
    let versions = base.extrinsic_header().unwrap().supported_versions;
    let versions_len = compact_of(u32::try_from(versions.len()).unwrap()).len();
    let trailer =
        offset_of(subtensor_metadata::METADATA, versions).checked_sub(versions_len).unwrap();
    let outer_at = offset_of(subtensor_metadata::METADATA, outer.bytes());
    let outer_end = outer_at.checked_add(outer.bytes().len()).unwrap();
    let outer_count_at = outer_at.checked_sub(compact_of(outer.len()).len()).unwrap();
    assert!(outer_end < pallets_at);
    let added = u32::try_from(extra).unwrap();
    let mut output = Vec::from(&subtensor_metadata::METADATA[..outer_count_at]);
    push_compact(u128::from(outer.len().checked_add(added).unwrap()), &mut output);
    output.extend_from_slice(outer.bytes());
    for (index, &id) in ids.iter().enumerate() {
        push_bytes(format!("ExtraCalls{index}").as_bytes(), &mut output);
        output.extend_from_slice(&[4, 0]);
        push_compact(u128::from(admin_ty), &mut output);
        output.extend_from_slice(&[0, 0, id, 0]);
    }
    output.extend_from_slice(&subtensor_metadata::METADATA[outer_end..pallets_at]);
    push_compact(u128::from(pallet_count.checked_add(added).unwrap()), &mut output);
    output.extend_from_slice(&subtensor_metadata::METADATA[pallet_bytes_at..trailer]);
    for (index, &id) in ids.iter().enumerate() {
        push_bytes(format!("ExtraCalls{index}").as_bytes(), &mut output);
        output.extend_from_slice(&[0, 1]);
        push_compact(u128::from(admin_ty), &mut output);
        output.extend_from_slice(&[0, 0, 0, 0, 0, 0, id, 0, 1]);
    }
    output.extend_from_slice(&subtensor_metadata::METADATA[trailer..]);
    output
}
