//! Facts precomputed over the type graph: fixed sizes, zero-sized types, depths and the
//! workspace they need, on the pinned metadata with types added.

use bittensor_metadata::cursor::{CursorError, Node, ValueCursor};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::StorageEntryType;
use bittensor_metadata::decode::{FixedSizeError, QueryError, census};
use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::bits::BitSequenceDef;
use bittensor_metadata::registry::variant::{Variant, Variants};
use bittensor_metadata::registry::{PortableType, Primitive, TypeDef, TypeId, portable};
use bittensor_metadata::value::walk::{self, Target};
use bittensor_metadata::value::{Resolver, WalkError};

use crate::builder::{self, FirstTypes};

/// Primitives a reachable ladder level holds, one of each.
const PRIMITIVES: u8 = 15;

/// Whether a count of calls also looks each call up by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lookups {
    Checked,
    Counted,
}

/// The types the compact-unit test adds.
#[derive(Debug, Clone, Copy)]
struct CompactIds {
    /// A compact over the unary ladder.
    compact: TypeId,
    /// The unit the ladder ends in.
    unit: TypeId,
    /// A pair of units.
    pair: TypeId,
    /// A compact over the pair.
    invalid: TypeId,
    /// A pair of the first compact.
    parent: TypeId,
}

impl CompactIds {
    /// The types added from `count` on, over a ladder of `unary` levels.
    fn new(count: u32, unary: u32) -> Self {
        let unit = count.checked_add(unary).unwrap().checked_add(1).unwrap();
        Self {
            compact: builder::id(count),
            unit: builder::id(unit),
            pair: builder::id(unit.checked_add(1).unwrap()),
            invalid: builder::id(unit.checked_add(2).unwrap()),
            parent: builder::id(unit.checked_add(3).unwrap()),
        }
    }
}

/// The decoded metadata read through the required resolver questions alone, as a registry
/// without the decoded indexes.
struct Plain<'metadata>(&'metadata Metadata<'metadata>);

impl<'metadata> Resolver<'metadata> for Plain<'metadata> {
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'metadata>, QueryError> {
        self.0.resolve(id)
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'metadata>, QueryError> {
        self.0.resolve_definition(id)
    }

    fn cursor_base(&self) -> &'metadata [u8] {
        self.0.bytes()
    }

    fn type_bound(&self) -> Option<u32> {
        Some(self.0.type_count())
    }
}

/// Returns `count` plus `offset`.
fn added(count: u32, offset: u32) -> u32 {
    count.checked_add(offset).unwrap()
}

/// A tuple of the type `next` twice.
fn pair(next: u32) -> Vec<u8> {
    builder::tuple(&[next, next])
}

/// The target of type `ty`, any variant.
const fn target(ty: TypeId) -> Target {
    Target { ty, variant_index: None }
}

#[test]
fn initialization_admits_a_forty_level_shared_fixed_graph() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    for (levels, zero) in [(6_u32, false), (40, false), (40, true)] {
        let mut definitions: Vec<Vec<u8>> =
            (0..levels).map(|index| pair(count + index + 1)).collect();
        definitions.push(if zero { builder::tuple(&[]) } else { vec![5, 3] });
        let changed = builder::with_added_types(&definitions, Some(0));
        let mut work = builder::workspace(&changed);
        let metadata = Metadata::init(&changed, &mut work).unwrap();
        let root =
            metadata.transaction_extension_cursor().unwrap().next(&metadata).unwrap().unwrap();
        assert_eq!(metadata.zero_sized_at_depth(root.ty, Depth::ROOT), Ok(zero));
        let fixed = metadata.canonical_fixed_size(builder::id(count));
        if zero {
            assert_eq!(fixed, Ok(Some(0)));
            walk::validate(&metadata, builder::id(count), &[]).unwrap();
            let mut values = ValueCursor::new(&metadata, builder::id(count), &[]);
            assert_eq!(values.next_node().unwrap().unwrap().child_count, 2);
            assert_eq!(values.skip(), Ok(true));
            assert_eq!(values.next_node(), Ok(None));
        } else if levels == 6 {
            assert_eq!(fixed, Ok(Some(64)));
        } else {
            assert_eq!(fixed, Err(FixedSizeError::Malformed));
        }
    }
}

#[test]
fn fixed_graph_facts_preserve_exact_depth() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    for levels in [63_u32, 64, 65] {
        let mut definitions: Vec<Vec<u8>> =
            (0..levels).map(|index| builder::tuple(&[count + index + 1])).collect();
        definitions.push(builder::tuple(&[]));
        definitions.push(builder::primitive(Primitive::U8));
        definitions.push(builder::tuple(&[count + levels + 1, count]));
        let changed = builder::with_added_types(&definitions, None);
        let mut work = builder::workspace(&changed);
        let metadata = Metadata::init(&changed, &mut work).unwrap();
        let root = builder::id(count);
        let below = Depth::ROOT.descend().unwrap();
        if levels <= 64 {
            assert_eq!(metadata.canonical_fixed_size(root), Ok(Some(0)));
            assert_eq!(metadata.zero_sized_at_depth(root, Depth::ROOT), Ok(true));
            walk::validate(&metadata, root, &[]).unwrap();
        } else {
            assert_eq!(metadata.canonical_fixed_size(root), Err(FixedSizeError::NestingTooDeep));
            assert_eq!(
                metadata.zero_sized_at_depth(root, Depth::ROOT),
                Err(FixedSizeError::NestingTooDeep)
            );
            assert_eq!(walk::validate(&metadata, root, &[]), Err(WalkError::NestingTooDeep));
        }
        let parent = builder::id(count + levels + 2);
        if levels == 63 {
            assert_eq!(metadata.zero_sized_at_depth(root, below), Ok(true));
            walk::validate(&metadata, parent, &[1]).unwrap();
        } else {
            assert_eq!(
                metadata.zero_sized_at_depth(root, below),
                Err(FixedSizeError::NestingTooDeep)
            );
            assert_eq!(walk::validate(&metadata, parent, &[1]), Err(WalkError::NestingTooDeep));
        }
    }
}

/// Returns the pinned metadata with, from `count` on, a two-type cycle, arrays of zero and of
/// `u32::MAX` elements, a `u8`, a `str`, a tuple of the `str`, an enum over the `str`, and three
/// tuples over the arrays.
fn array_graph(count: u32) -> Vec<u8> {
    let mut definitions = vec![builder::tuple(&[added(count, 1)]), builder::tuple(&[count])];
    let arrays = [(0, count), (u32::MAX, added(count, 6)), (u32::MAX, added(count, 3))];
    for (length, element) in arrays {
        definitions.push(builder::array(length, element));
    }
    definitions.push(builder::array(u32::MAX, added(count, 4)));
    definitions.push(builder::primitive(Primitive::U8));
    definitions.push(builder::primitive(Primitive::Str));
    definitions.push(builder::tuple(&[added(count, 7)]));
    definitions.push(vec![1, 4, 4, b'V', 0, 0, 0]);
    for children in [[3_u32, 6, 7], [7, 3, 6], [4, 3, 3]] {
        definitions.push(builder::tuple(&children.map(|child| added(count, child))));
    }
    builder::with_added_types(&definitions, None)
}

#[test]
fn fixed_graph_facts_preserve_cycles_zero_arrays_and_machine_extents() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let changed = array_graph(count);
    let mut work = builder::workspace(&changed);
    let metadata = Metadata::init(&changed, &mut work).unwrap();
    for index in [0, 1, 7, 8, 9, 10, 11] {
        assert_eq!(metadata.canonical_fixed_size(builder::id(count + index)), Ok(None));
    }
    let terminal = Depth::try_from_level(64).unwrap();
    assert_eq!(metadata.zero_sized_at_depth(builder::id(count + 2), terminal), Ok(true));
    assert_eq!(metadata.canonical_fixed_size(builder::id(count + 2)), Ok(Some(0)));
    assert_eq!(metadata.canonical_fixed_size(builder::id(count + 3)), Ok(Some(u32::MAX)));
    let product = usize::try_from(u64::from(u32::MAX) * u64::from(u32::MAX)).unwrap();
    assert_eq!(metadata.fixed_encoded_len(builder::id(count + 4)), Ok(Some(product)));
    assert_eq!(
        metadata.canonical_fixed_size(builder::id(count + 4)),
        Err(FixedSizeError::Malformed)
    );
    assert_eq!(metadata.fixed_encoded_len(builder::id(count + 12)), Ok(Some(usize::MAX)));
    assert_eq!(
        metadata.canonical_fixed_size(builder::id(count + 12)),
        Err(FixedSizeError::Malformed)
    );
    assert_eq!(metadata.fixed_encoded_len(builder::id(count + 5)), Err(FixedSizeError::Malformed));
    assert_eq!(metadata.zero_sized_at_depth(builder::id(count + 5), Depth::ROOT), Ok(false));
}

#[test]
fn portable_definitions_admit_every_wire_type_id_below_the_bound() {
    for high in [(1_u32 << 29_u32) - 1, 1 << 29_u32, u32::MAX - 1] {
        let array_type = builder::portable_type(0, &[], &builder::array(u32::MAX, high));
        let (array_decoded, array_rest) =
            portable::decode_portable_type(&array_type, u32::MAX).unwrap();
        assert_eq!(array_decoded.type_def, TypeDef::Array { len: u32::MAX, ty: builder::id(high) });
        assert_eq!(array_rest, &[0_u8; 0]);
        let bits = builder::portable_type(0, &[], &builder::bit_sequence(high, high - 1));
        let (bits_decoded, bits_rest) = portable::decode_portable_type(&bits, u32::MAX).unwrap();
        let expected =
            BitSequenceDef { store_type: builder::id(high), order_type: builder::id(high - 1) };
        assert_eq!(bits_decoded.type_def, TypeDef::BitSequence(expected));
        assert_eq!(bits_rest, &[0_u8; 0]);
    }
    let invalid = builder::portable_type(0, &[], &builder::sequence(u32::MAX));
    let _: portable::DefinitionError =
        portable::decode_portable_type(&invalid, u32::MAX).unwrap_err();
}

/// Returns every node of the value of `root` in `metadata`, read three at a time.
fn batched_nodes<'bytes>(metadata: &'bytes Metadata<'bytes>, root: TypeId) -> Vec<Node<'bytes>> {
    let mut batched = ValueCursor::new(metadata, root, &[]);
    let mut observed = Vec::new();
    let mut done = false;
    while !done {
        let mut output = [None; 3];
        let batch = batched.next_nodes(|node, slot| *slot = Some(node), &mut output).unwrap();
        observed.extend(output[..batch.written].iter().map(|node| node.unwrap()));
        done = batch.done;
    }
    observed
}

#[test]
fn zero_graph_validation_preserves_every_cursor_node() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let mut definitions: Vec<Vec<u8>> = (0..6).map(|index| pair(count + index + 1)).collect();
    definitions.push(builder::tuple(&[]));
    let changed = builder::with_added_types(&definitions, None);
    let mut work = builder::workspace(&changed);
    let metadata = Metadata::init(&changed, &mut work).unwrap();
    let root = builder::id(count);
    assert_eq!(walk::contains(&metadata, root, &[], target(builder::id(count + 6))), Ok(true));
    assert_eq!(walk::contains(&metadata, root, &[], target(builder::id(count - 1))), Ok(false));
    assert_eq!(walk::validate(&metadata, root, &[1]), Err(WalkError::Malformed));
    let plain = Plain(&metadata);
    let mut indexed = ValueCursor::new(&metadata, root, &[]);
    let mut reference = ValueCursor::new(&plain, root, &[]);
    let mut expected = Vec::new();
    while let Some(node) = reference.next_node().unwrap() {
        assert_eq!(indexed.next_node().unwrap(), Some(node));
        assert_eq!(node.type_id, builder::id(count + u32::from(node.depth)));
        assert_eq!(node.encoded, &[0_u8; 0]);
        assert_eq!(node.child_count, if node.depth == 6 { 0 } else { 2 });
        expected.push(node);
    }
    assert_eq!(expected.len(), 127);
    assert_eq!(indexed.next_node(), Ok(None));
    assert_eq!(batched_nodes(&metadata, root), expected);
}

#[test]
fn zero_graph_validation_retains_canonical_nonzero_leaves() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let scalars = builder::with_added_types(
        &[
            builder::tuple(&[count + 1]),
            builder::primitive(Primitive::Bool),
            builder::primitive(Primitive::Char),
        ],
        None,
    );
    let mut scalar_work = builder::workspace(&scalars);
    let scalar = Metadata::init(&scalars, &mut scalar_work).unwrap();
    assert_eq!(scalar.canonical_fixed_size(builder::id(count + 1)), Ok(Some(1)));
    assert_eq!(scalar.canonical_fixed_size(builder::id(count + 2)), Ok(Some(4)));
    assert_eq!(walk::validate(&scalar, builder::id(count + 1), &[2]), Err(WalkError::Malformed));
    assert_eq!(
        walk::validate(&scalar, builder::id(count + 2), &[0, 0xD8, 0, 0]),
        Err(WalkError::Malformed)
    );
    walk::validate(&scalar, builder::id(count + 1), &[1]).unwrap();
    walk::validate(&scalar, builder::id(count + 2), &[0x41, 0, 0, 0]).unwrap();
    let mut invalid = ValueCursor::new(&scalar, builder::id(count), &[2]);
    assert!(invalid.next_node().unwrap().is_some());
    let before = invalid;
    assert_eq!(invalid.skip(), Err(CursorError::Malformed));
    assert_eq!(invalid, before);
}

#[test]
fn zero_graph_validation_admits_the_longest_four_byte_length() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let repeated_types =
        [builder::sequence(count + 2), builder::array(u32::MAX, count + 2), builder::tuple(&[])];
    let repeated_bytes = builder::with_added_types(&repeated_types, None);
    let mut repeated_work = builder::workspace(&repeated_bytes);
    let repeated = Metadata::init(&repeated_bytes, &mut repeated_work).unwrap();
    let length = (1_u32 << 30_u32) - 1;
    let encoded = builder::compact_of(length);
    assert_eq!(encoded.len(), 4);
    walk::validate(&repeated, builder::id(count), &encoded).unwrap();
    walk::validate(&repeated, builder::id(count + 1), &[]).unwrap();
    let mut values = ValueCursor::new(&repeated, builder::id(count), &encoded);
    assert_eq!(values.next_node().unwrap().unwrap().child_count, usize::try_from(length).unwrap());
    assert_eq!(values.skip(), Ok(true));
    assert_eq!(values.next_node(), Ok(None));
}

/// Requires `opened`, the pinned metadata with `extra` plain `System` entries added, to keep
/// the pinned facts and find every entry.
fn check_extra_storage(opened: &Metadata<'_>, base: &Metadata<'_>, extra: usize) {
    assert_eq!(opened.type_count(), base.type_count());
    assert_eq!(opened.ss58_prefix(), base.ss58_prefix());
    assert_eq!(opened.spec_name(), base.spec_name());
    assert_eq!(opened.spec_version(), base.spec_version());
    for index in 0..extra {
        let name = format!("Zz{index:06}");
        let found = opened.storage_entry_by_name(b"System", name.as_bytes()).unwrap().unwrap();
        assert_eq!(found.entry.ty, StorageEntryType::Plain(builder::id(0)));
    }
    assert!(opened.storage_entry_by_name(b"System", b"Account").unwrap().is_some());
}

#[test]
fn exact_workspace_admits_metadata_across_the_type_sized_storage_staging_boundary() {
    let mut base_work = builder::workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, &mut base_work).unwrap();
    for extra in [309, 310, 311, 422, 1095] {
        let changed = builder::with_extra_system_storage(extra);
        let required = census::workspace_len(&changed).unwrap();
        for factor in [1, 2, 8] {
            let mut allocation = vec![0_u8; required * factor + 3];
            for offset in 0..4 {
                let work = &mut allocation[offset..offset + required * factor];
                let opened = Metadata::init(&changed, work).unwrap();
                check_extra_storage(&opened, &base, extra);
            }
        }
    }
}

/// Returns whether the short-staging test opens with a workspace of `length` bytes at
/// `offset`: every length at the first offset; at the others, the first lengths, the staging
/// sizes `staging`, half and three quarters of `required`, and its end.
fn sampled(offset: usize, length: usize, required: usize, staging: &[usize]) -> bool {
    let mut near_staging = false;
    for &candidate in staging {
        let above = length.checked_add(3).unwrap() >= candidate;
        near_staging |= above && length <= candidate.checked_add(3).unwrap();
    }
    let anchored = offset == 0 || near_staging;
    let near_ends = length <= 3 || length.checked_add(3).unwrap() >= required;
    let fractions = length == required / 2 || length == required.checked_mul(3).unwrap() / 4;
    anchored || near_ends || fractions
}

/// Requires opening `bytes` in a workspace of each sampled length at `offset` of `allocation`
/// to measure `required`, and to open exactly when the workspace holds it.
fn check_short_opens(
    bytes: &[u8],
    base: &Metadata<'_>,
    offset: usize,
    staging: &[usize],
    allocation: &mut [u8],
) {
    let required = census::workspace_len(bytes).unwrap();
    for length in 0..required.checked_add(2).unwrap() {
        if !sampled(offset, length, required, staging) {
            continue;
        }
        let mut measured = 0xA5;
        let opened =
            Metadata::open(bytes, &mut allocation[offset..][..length], &mut measured).unwrap();
        assert_eq!(opened.is_none(), length < required);
        assert_eq!(measured, required);
        if let Some(metadata) = opened {
            assert_eq!(metadata.spec_name(), base.spec_name());
            assert_eq!(metadata.type_count(), base.type_count());
        }
    }
}

#[test]
fn short_staging_publishes_the_complete_measured_requirement() {
    let mut base_work = builder::workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, &mut base_work).unwrap();
    let type_count = builder::counts(subtensor_metadata::METADATA).type_count;
    let staging = [12_usize, 16, 20, 24].map(|per_type| per_type * type_count);
    let expanded = builder::with_extra_system_storage(422);
    for bytes in [subtensor_metadata::METADATA, expanded.as_slice()] {
        let required = census::workspace_len(bytes).unwrap();
        let mut allocation = vec![0_u8; required * 2 + 3];
        for offset in 0..4 {
            check_short_opens(bytes, &base, offset, &staging, &mut allocation);
            let mut measured = 0xA5;
            let opened =
                Metadata::open(bytes, &mut allocation[offset..][..required * 2], &mut measured);
            assert!(opened.unwrap().is_some());
            assert_eq!(measured, required);
        }
    }
    assert_eq!(
        builder::counts(&expanded).storage,
        builder::counts(subtensor_metadata::METADATA).storage + 422
    );
}

/// One level of a reachable ladder of `levels` from `count` on: every primitive, the unit, the
/// three later leaves and the next level.
fn reachable_level(count: u32, levels: u32, index: u32) -> Vec<u8> {
    let unit = added(count, levels);
    let mut children = Vec::new();
    for primitive_index in 1..=u32::from(PRIMITIVES) {
        children.push(added(unit, primitive_index));
    }
    children.push(unit);
    for leaf in 1..4 {
        children.push(added(unit, u32::from(PRIMITIVES).checked_add(leaf).unwrap()));
    }
    children.push(added(count, index.checked_add(1).unwrap()));
    builder::tuple(&children)
}

/// Returns the pinned metadata with a reachable ladder of `levels` from `count` on, rooted at
/// the first extension.
fn reachable_ladder(count: u32, levels: u32) -> Vec<u8> {
    let mut definitions = Vec::new();
    for index in 0..levels {
        definitions.push(reachable_level(count, levels, index));
    }
    definitions.push(builder::tuple(&[]));
    for index in 0..PRIMITIVES {
        definitions.push(builder::primitive(Primitive::try_from_index(index).unwrap()));
    }
    definitions.push(builder::compact_def(added(count, levels.checked_add(4).unwrap())));
    definitions.push(vec![0, 0]);
    definitions.push(vec![1, 0]);
    builder::with_added_types(&definitions, Some(0))
}

#[test]
fn reachable_ladders_enqueue_each_leaf_once() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    for levels in [63_u32, 64, 65, 66] {
        let changed = reachable_ladder(count, levels);
        if levels == 66 {
            assert_eq!(builder::opens(&changed), Err(builder::MALFORMED));
            continue;
        }
        let mut work = builder::workspace(&changed);
        let metadata = Metadata::init(&changed, &mut work).unwrap();
        let first = usize::try_from(count).unwrap();
        let level_count = usize::try_from(levels).unwrap();
        for index in first..first + level_count {
            assert!(metadata.extrinsic_type_accessible(index));
        }
        for index in first + level_count..first + level_count + 19 {
            assert!(!metadata.extrinsic_type_accessible(index));
        }
    }
}

/// Requires `call`, of the pallet at `pallet_index` named `pallet_name`, to be found by name
/// with its indexes.
fn check_call_lookups(
    opened: &Metadata<'_>,
    pallet_index: u8,
    pallet_name: &[u8],
    call: &Variant<'_>,
    variants: &Variants<'_>,
) {
    let encoding = opened.call_encoding(pallet_name, call.name).unwrap().unwrap();
    let found = opened.call_by_name(pallet_name, call.name).unwrap().unwrap();
    assert_eq!((encoding.pallet_index, encoding.call_index), (pallet_index, call.index));
    assert_eq!((found.pallet_index, found.call.index), (pallet_index, call.index));
    assert_eq!(found.call.name, call.name);
    assert_eq!(found.call.fields.len(), call.fields.len());
    let call_type = opened.call_type(pallet_name, call.name).unwrap();
    assert_eq!(call_type, Some(opened.call_ty()));
    assert_eq!(variants.by_index(call.index).unwrap().unwrap().index, call.index);
}

/// Returns the calls of the pallet at `index`, none when there is no pallet or it has no calls.
fn pallet_calls(opened: &Metadata<'_>, index: u8, lookups: Lookups) -> usize {
    let Some(pallet_name) = opened.pallet_name(index).unwrap() else { return 0 };
    let Some(outer) = opened.variant_by_name(opened.call_ty(), pallet_name).unwrap() else {
        return 0;
    };
    let calls_ty = outer.fields.iter().next().unwrap().unwrap().ty;
    let TypeDef::Variant(variants) = opened.resolve_definition(calls_ty).unwrap() else {
        panic!("a pallet's calls are an enum");
    };
    assert!(matches!(variants, Variants::Indexed(_)));
    let mut total = 0_usize;
    for read in &variants {
        let call = read.unwrap();
        total = total.checked_add(1).unwrap();
        if lookups == Lookups::Checked {
            check_call_lookups(opened, index, pallet_name, &call, &variants);
        }
    }
    assert!(opened.call_encoding(pallet_name, b"missing_call").unwrap().is_none());
    assert!(opened.call_by_name(pallet_name, b"missing_call").unwrap().is_none());
    assert!(opened.call_type(pallet_name, b"missing_call").unwrap().is_none());
    total
}

/// Opens `bytes` in `work` and returns the calls of every pallet.
fn call_total(bytes: &[u8], lookups: Lookups, work: &mut [u8]) -> usize {
    let opened = Metadata::init(bytes, work).unwrap();
    let mut total = 0_usize;
    for index in 0..=u8::MAX {
        total = total.checked_add(pallet_calls(&opened, index, lookups)).unwrap();
    }
    total
}

/// Looks calls up by name only in the first exact workspace, which keeps the test short.
const fn lookups_at(alignment: usize, capacity: usize, required: usize) -> Lookups {
    if alignment == 0 && capacity == required { Lookups::Checked } else { Lookups::Counted }
}

#[test]
fn shared_call_enums_use_one_complete_variant_index() {
    let base_pallets = builder::counts(subtensor_metadata::METADATA).pallets;
    for (extra, expected_total) in [(4_usize, 1_015_usize), (224, 32_695)] {
        let changed = builder::with_shared_call_pallets(extra);
        let required = census::workspace_len(&changed).unwrap();
        let mut backing = vec![0_u8; required * 2 + 4];
        assert_eq!(builder::counts(&changed).pallets, base_pallets + extra);
        for alignment in 0..4 {
            let mut reported = 0;
            let short =
                Metadata::open(&changed, &mut backing[alignment..][..required - 1], &mut reported);
            assert_eq!((short, reported), (Ok(None), required));
            for capacity in [required, required * 2] {
                let work = &mut backing[alignment..][..capacity];
                let lookups = lookups_at(alignment, capacity, required);
                assert_eq!(call_total(&changed, lookups, work), expected_total);
            }
        }
    }
}

#[test]
fn borrowed_metadata_byte_references_retain_their_complete_owner_extent() {
    let mut backing = vec![0_u8; subtensor_metadata::METADATA.len() + 8];
    // reason: the backing holds the metadata from offset 4 with bytes to spare on both sides.
    for (slot, &byte) in backing[4..].iter_mut().zip(subtensor_metadata::METADATA) {
        *slot = byte;
    }
    let bytes = &backing[4..4 + subtensor_metadata::METADATA.len()];
    let mut work = builder::workspace(bytes);
    let metadata = Metadata::init(bytes, &mut work).unwrap();
    let straddling = subtensor_metadata::METADATA.len() + 3;
    for outside in [&backing[3..4], &backing[backing.len()..], &backing[straddling..straddling + 2]]
    {
        assert_eq!(metadata.byte_slice_ref(outside), Err(QueryError::Malformed));
    }
    for inside in [&bytes[..0], bytes, &bytes[bytes.len()..]] {
        let reference = metadata.byte_slice_ref(inside).unwrap();
        assert_eq!(reference.offset, builder::offset_of(bytes, inside));
        assert_eq!(metadata.byte_slice(reference), Ok(inside));
    }
}

/// Returns the pinned metadata with the compact-unit types from `count` on over a ladder of
/// `unary` levels.
fn compact_unit_graph(count: u32, unary: u32) -> Vec<u8> {
    let unit = added(count, unary.checked_add(1).unwrap());
    let mut definitions = vec![builder::compact_def(added(count, 1))];
    for index in 1..=unary {
        definitions.push(builder::tuple(&[added(count, index.checked_add(1).unwrap())]));
    }
    definitions.push(builder::tuple(&[]));
    definitions.push(builder::tuple(&[unit, unit]));
    definitions.push(builder::compact_def(added(unit, 1)));
    definitions.push(builder::tuple(&[count, count]));
    builder::with_added_types(&definitions, None)
}

/// Requires the pair of compacts over a ladder of `required` levels to be zero-sized and
/// contain itself within the depth budget, and to fail past it.
fn check_compact_parent(metadata: &Metadata<'_>, ids: &CompactIds, required: u32) {
    if required < 64 {
        assert_eq!(metadata.fixed_encoded_len(ids.parent), Ok(Some(0)));
        walk::validate(metadata, ids.parent, &[]).unwrap();
        assert_eq!(walk::contains(metadata, ids.parent, &[], target(ids.parent)), Ok(true));
        assert_eq!(walk::contains(metadata, ids.parent, &[], target(ids.unit)), Ok(false));
    } else {
        assert_eq!(metadata.fixed_encoded_len(ids.parent), Err(FixedSizeError::NestingTooDeep));
        assert_eq!(walk::validate(metadata, ids.parent, &[]), Err(WalkError::NestingTooDeep));
    }
}

/// Requires the compact over a ladder of `required` levels to be zero-sized down to the last
/// level that holds it, and to fail one level below.
fn check_compact_within(metadata: &Metadata<'_>, ids: &CompactIds, count: u32, required: u32) {
    let compact = ids.compact;
    assert_eq!(metadata.fixed_encoded_len(compact), Ok(Some(0)));
    assert_eq!(metadata.zero_sized_at_depth(compact, Depth::ROOT), Ok(true));
    walk::validate(metadata, compact, &[]).unwrap();
    for inner in [compact, ids.unit, builder::id(added(count, 1))] {
        assert_eq!(walk::contains(metadata, compact, &[], target(inner)), Ok(false));
    }
    let last = 64_u32.checked_sub(required).unwrap();
    let at = Depth::try_from_level(u8::try_from(last).unwrap()).unwrap();
    assert_eq!(metadata.zero_sized_at_depth(compact, at), Ok(true));
    let found = walk::contains_at_depth(metadata, compact, &[], Some(target(ids.unit)), at);
    assert_eq!(found, Ok((false, &[][..])));
    let beyond =
        Depth::try_from_level(u8::try_from(last.checked_add(1).unwrap()).unwrap()).unwrap();
    assert_eq!(metadata.zero_sized_at_depth(compact, beyond), Err(FixedSizeError::NestingTooDeep));
    let deeper = walk::contains_at_depth(metadata, compact, &[], Some(target(ids.unit)), beyond);
    assert_eq!(deeper, Err(WalkError::NestingTooDeep));
    check_compact_parent(metadata, ids, required);
}

#[test]
fn compact_unit_zero_summaries_retain_primitive_and_depth_semantics() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    for unary in [64_u32, 65, 0, 1, 62, 63] {
        let changed = compact_unit_graph(count, unary);
        let mut work = builder::workspace(&changed);
        let metadata = Metadata::init(&changed, &mut work).unwrap();
        let ids = CompactIds::new(count, unary);
        let required = unary + 1;
        if required <= 64 {
            check_compact_within(&metadata, &ids, count, required);
        } else {
            assert_eq!(metadata.fixed_encoded_len(ids.compact), Ok(None));
            assert_eq!(metadata.zero_sized_at_depth(ids.compact, Depth::ROOT), Ok(false));
            assert_eq!(walk::validate(&metadata, ids.compact, &[]), Err(WalkError::NestingTooDeep));
        }
        assert_eq!(metadata.fixed_encoded_len(ids.pair), Ok(Some(0)));
        assert_eq!(metadata.fixed_encoded_len(ids.invalid), Ok(None));
        assert_eq!(metadata.zero_sized_at_depth(ids.invalid, Depth::ROOT), Ok(false));
        assert_eq!(walk::validate(&metadata, ids.invalid, &[]), Err(WalkError::InvalidField));
        assert_eq!(
            walk::contains(&metadata, ids.invalid, &[], target(ids.pair)),
            Err(WalkError::InvalidField)
        );
    }
}
