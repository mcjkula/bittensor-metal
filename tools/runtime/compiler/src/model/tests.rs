//! Model tests for the runtime compiler, on portable types read through the metadata decoder.
use allocators::{AllocationCounts, CountingSystem};
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::depth::{self, Depth};
use bittensor_metadata::registry::TypeDef;
use bittensor_metadata::registry::bits::BitSequenceDef;

use crate::growth::GrowError;
use crate::model::analysis::{self, MaximumError, MaximumSize, RecursionWork};
use crate::model::operation::{Operation, OperationDefinition, OperationName, Parameter};
use crate::model::tests::synthetic::{Definition, Field, Variant};
use crate::model::{
    self, DecodedRole, DeriveError, Identity, Model, ModelError, PathOwnership, Type, construction,
    equality, inhabited, paths,
};
use crate::table::Table;

pub(crate) mod synthetic;

#[global_allocator]
static HEAP: CountingSystem = CountingSystem;

#[test]
fn recursion_walk_reuses_its_work_without_allocating() {
    let children = [vec![2, 3], vec![2, 4], vec![5], vec![4], vec![5], vec![]];
    let mut recursive = vec![false; children.len()];
    let mut work = RecursionWork::with_vertices(children.len()).unwrap();
    analysis::mark_recursive(&children, &mut recursive, &mut work).unwrap();
    assert_eq!(recursive, [false; 6]);
    let before = CountingSystem::counts();
    analysis::mark_recursive(&children, &mut recursive, &mut work).unwrap();
    let after = CountingSystem::counts();
    assert_eq!(recursive, [false; 6]);
    assert_eq!(after.since(before), AllocationCounts::ZERO);
}

#[test]
fn collecting_children_reuses_the_buffer_across_definitions() {
    let first = TypeDef::Array { len: 2, ty: synthetic::id(1) };
    let next = TypeDef::BitSequence(BitSequenceDef {
        store_type: synthetic::id(3),
        order_type: synthetic::id(4),
    });
    let mut children = Vec::with_capacity(2);
    analysis::definition_children(&first, &mut children).unwrap();
    children.clear();
    let before = CountingSystem::counts();
    analysis::definition_children(&next, &mut children).unwrap();
    let after = CountingSystem::counts();
    assert_eq!(children, [synthetic::id(3), synthetic::id(4)]);
    assert_eq!(after.since(before), AllocationCounts::ZERO);
}

#[test]
fn type_analyses_run_without_allocating() {
    let fields: &[Field<'_>] = &[synthetic::field(Some("value"), 1)];
    let wires = [
        synthetic::encode(0, &[], &Definition::Composite { fields }),
        synthetic::encode(1, &[], &Definition::Primitive { index: synthetic::U32 }),
    ];
    let types = types_of(&wires, &[None, Some(4)]);
    let position = synthetic::identity(2);
    let table = Table { types: &types, position: &position };
    let mut memo = vec![None; types.len()];
    let before = CountingSystem::counts();
    let max = analysis::max_encoded_size(&table, synthetic::id(0), Depth::ROOT, &mut memo).unwrap();
    let equal = equality::equal_definitions(&table, &types[0], &types[0], Depth::ROOT).unwrap();
    let value = inhabited::has_value(&table, synthetic::id(0), Depth::ROOT).unwrap();
    let after = CountingSystem::counts();
    assert_eq!(max, MaximumSize { size: Some(4), visited_depth: 1 });
    assert!(equal);
    assert!(value);
    assert_eq!(after.since(before), AllocationCounts::ZERO);
}

/// Wires and fixed sizes of a registry under construction.
struct Registry {
    /// One wire per type id.
    wires: Vec<Vec<u8>>,
    /// One fixed size per type id.
    fixed: Vec<Option<u32>>,
}

impl Registry {
    fn set(&mut self, index: u32, definition: &Definition<'_>, size: Option<u32>) {
        let slot = usize::try_from(index).unwrap();
        self.wires[slot] = synthetic::encode(index, &[], definition);
        self.fixed[slot] = size;
    }
}

fn model(types: Vec<Type<'_>>, position: Vec<Option<u32>>) -> Model<'_> {
    Model {
        identity: Identity {
            runtime_name: b"test",
            metadata_hash: [0; 32],
            spec_version: 1,
            transaction_version: 1,
        },
        operations: Vec::new(),
        types,
        position,
        outer_call: synthetic::id(0),
    }
}

fn types_of<'wire>(wires: &'wire [Vec<u8>], fixed: &[Option<u32>]) -> Vec<Type<'wire>> {
    let count = u32::try_from(wires.len()).unwrap();
    // reason: every test passes one fixed size per wire.
    wires.iter().zip(fixed).map(|(wire, &size)| synthetic::read(wire, count, size)).collect()
}

#[test]
fn type_definition_equality_rejects_traversal_beyond_metadata_depth() {
    let chain = u32::from(depth::MAX_TYPE_NESTING) + 2;
    let mut wires = Vec::new();
    for index in 0..chain * 2 {
        let offset = if index < chain { 0 } else { chain };
        let local = index - offset;
        let definition = if local + 1 == chain {
            Definition::Primitive { index: synthetic::U8 }
        } else {
            Definition::Sequence { ty: offset + local + 1 }
        };
        wires.push(synthetic::encode(index, &[], &definition));
    }
    let types = types_of(&wires, &vec![None; wires.len()]);
    let position = synthetic::identity(chain * 2);
    let table = Table { types: &types, position: &position };
    let left = &types[0];
    let right = &types[usize::try_from(chain).unwrap()];
    assert_eq!(
        equality::equal_definitions(&table, left, right, Depth::ROOT),
        Err(ModelError::NestingTooDeep)
    );
}

#[test]
fn equal_and_unequal_path_groups_retain_upstream_identities() {
    let generic = ["Example", "Generic"];
    let wires = [
        synthetic::encode(1, &generic, &Definition::Primitive { index: synthetic::U32 }),
        synthetic::encode(0, &generic, &Definition::Primitive { index: synthetic::U32 }),
        synthetic::encode(2, &["Other"], &Definition::Primitive { index: synthetic::U32 }),
    ];
    let mut types = types_of(&wires, &[Some(4); 3]);
    let position = vec![Some(1), Some(0), Some(2)];
    paths::classify(&mut types, &position).unwrap();
    assert_eq!(types[0].path_ownership, PathOwnership::Alias);
    assert_eq!(types[1].path_ownership, PathOwnership::Owner);
    assert!(types[1].has_path());
    assert!(!types[0].has_path());
    let owned = model(types.clone(), position.clone());
    assert_eq!(owned.path_owner(synthetic::id(1)).map(|entry| entry.index), Some(1));

    let unequal = [
        synthetic::encode(1, &generic, &Definition::Primitive { index: synthetic::I32 }),
        wires[1].clone(),
        wires[2].clone(),
    ];
    let mut split = types_of(&unequal, &[Some(4); 3]);
    paths::classify(&mut split, &position).unwrap();
    // reason: `split` holds three types and the list names the first two.
    for (ty, source) in split.iter().take(2).zip([1, 0]) {
        assert_eq!(ty.path_ownership, PathOwnership::Anonymous);
        assert_eq!(ty.source.type_id, synthetic::id(source));
        assert_eq!(ty.path, [b"Example".as_slice(), b"Generic"]);
        assert!(!ty.has_path());
    }
    assert_eq!(split[2].path_ownership, PathOwnership::Owner);
    let anonymous = model(split.clone(), position.clone());
    assert!(anonymous.path_owner(synthetic::id(1)).is_none());
    assert!(anonymous.path_owner(synthetic::id(0)).is_none());

    let pathless: Vec<Vec<u8>> = (0..3)
        .map(|index| {
            synthetic::encode(index, &[], &Definition::Primitive { index: synthetic::U32 })
        })
        .collect();
    for count in 1..=3 {
        let mut group = types_of(&pathless[..count], &vec![Some(4); count]);
        let mapping = synthetic::identity(u32::try_from(count).unwrap());
        paths::classify(&mut group, &mapping).unwrap();
        assert!(group.iter().all(|ty| ty.path_ownership == PathOwnership::Anonymous));
    }
}

#[test]
fn model_lookups_and_classification_reject_malformed_mappings() {
    let wires = [synthetic::encode(0, &[], &Definition::Primitive { index: synthetic::U8 })];
    let types = types_of(&wires, &[Some(1)]);
    let mapped = model(types, vec![Some(0), Some(1), Some(u32::MAX)]);
    assert_eq!(mapped.type_index(synthetic::id(0)), Some(0));
    assert!(mapped.type_by_id(synthetic::id(0)).is_some());
    for source in [1, 2, 3] {
        assert_eq!(mapped.type_index(synthetic::id(source)), None);
        assert!(mapped.type_by_id(synthetic::id(source)).is_none());
    }
    let empty = model(Vec::new(), Vec::new());
    assert_eq!(empty.type_borrows_encoded(synthetic::id(0)), Err(ModelError::Malformed));
    assert_eq!(empty.decoded_role(synthetic::id(0)), Err(ModelError::Malformed));
    assert_eq!(empty.type_reachable_from_input(synthetic::id(0)), Err(ModelError::Malformed));
    assert_eq!(empty.type_carries_data(synthetic::id(0)), Err(ModelError::Malformed));

    let dangling = [
        synthetic::encode(0, &[], &Definition::Compact { ty: 1 }),
        synthetic::encode(1, &[], &Definition::Primitive { index: synthetic::U8 }),
    ];
    let compact = types_of(&dangling, &[None, Some(1)]);
    let position = vec![Some(0)];
    let table = Table { types: &compact[..1], position: &position };
    assert_eq!(
        inhabited::has_value(&table, synthetic::id(0), Depth::ROOT),
        Err(ModelError::Malformed)
    );
}

#[test]
fn compiler_analyses_enforce_the_metadata_child_edge_depth() {
    let limit = u32::from(depth::MAX_TYPE_NESTING);
    for edges in [limit - 1, limit, limit + 1] {
        let mut wires = Vec::new();
        let mut fixed = Vec::new();
        for offset in 0..=edges {
            let child = [offset + 1];
            let definition = if offset == 0 {
                Definition::Compact { ty: 1 }
            } else if offset == edges {
                Definition::Primitive { index: synthetic::U32 }
            } else {
                Definition::Tuple { items: &child }
            };
            wires.push(synthetic::encode(offset, &[], &definition));
            fixed.push(if offset == 0 { None } else { Some(4) });
        }
        let types = types_of(&wires, &fixed);
        let position = synthetic::identity(edges + 1);
        let table = Table { types: &types, position: &position };
        let mut memo = vec![None; types.len()];
        let maximum = analysis::max_encoded_size(&table, synthetic::id(0), Depth::ROOT, &mut memo);
        let inhabited = inhabited::has_value(&table, synthetic::id(0), Depth::ROOT);
        let equal = equality::equal_definitions(&table, &types[0], &types[0], Depth::ROOT);
        let borrows = model(types.clone(), position.clone()).type_borrows_encoded(synthetic::id(0));
        if edges <= limit {
            let visited_depth = u8::try_from(edges).unwrap();
            assert_eq!(maximum, Ok(MaximumSize { size: Some(5), visited_depth }));
            assert_eq!(inhabited, Ok(true));
            assert_eq!(equal, Ok(true));
            assert_eq!(borrows, Ok(false));
        } else {
            assert_eq!(maximum, Err(MaximumError::NestingTooDeep));
            assert_eq!(inhabited, Err(ModelError::NestingTooDeep));
            assert_eq!(equal, Err(ModelError::NestingTooDeep));
            assert_eq!(borrows, Err(ModelError::NestingTooDeep));
        }
    }
}

#[test]
fn recursive_alternatives_do_not_hide_an_inhabited_unit_alternative() {
    let next: &[Field<'_>] = &[synthetic::field(Some("next"), 0)];
    let variants: &[Variant<'_>] =
        &[synthetic::variant("Recurse", 0, next), synthetic::variant("Unit", 1, &[])];
    let wires = [synthetic::encode(0, &[], &Definition::Variant { variants })];
    let mut types = types_of(&wires, &[None]);
    types[0].recursive = true;
    let position = synthetic::identity(1);
    let table = Table { types: &types, position: &position };
    assert_eq!(inhabited::has_value(&table, synthetic::id(0), Depth::ROOT), Ok(true));
    let mut memo = vec![None; 1];
    let maximum =
        analysis::max_encoded_size(&table, synthetic::id(0), Depth::ROOT, &mut memo).unwrap();
    assert_eq!(maximum.size, None);

    let looped = [synthetic::encode(0, &[], &Definition::Composite { fields: next })];
    let only_loop = types_of(&looped, &[None]);
    let looping = Table { types: &only_loop, position: &position };
    assert_eq!(inhabited::has_value(&looping, synthetic::id(0), Depth::ROOT), Ok(false));

    // Mutually recursive pair: `A = B | Unit`, `B = A | B`, both inhabited when sharing one memo.
    let to_a: &[Field<'_>] = &[synthetic::field(Some("a"), 0)];
    let to_b: &[Field<'_>] = &[synthetic::field(Some("b"), 1)];
    let a_variants: &[Variant<'_>] =
        &[synthetic::variant("ViaB", 0, to_b), synthetic::variant("Unit", 1, &[])];
    let b_variants: &[Variant<'_>] =
        &[synthetic::variant("ViaA", 0, to_a), synthetic::variant("SelfB", 1, to_b)];
    let mutual_wires = [
        synthetic::encode(0, &[], &Definition::Variant { variants: a_variants }),
        synthetic::encode(1, &[], &Definition::Variant { variants: b_variants }),
    ];
    let mutual_types = types_of(&mutual_wires, &[None, None]);
    let mutual_pos = synthetic::identity(2);
    let mutual_table = Table { types: &mutual_types, position: &mutual_pos };
    let mut pair_memo = inhabited::Memo::with_types(2).unwrap();
    for id in [0, 1] {
        assert_eq!(
            inhabited::has_value_with_memo(
                &mutual_table,
                synthetic::id(id),
                Depth::ROOT,
                &mut pair_memo,
            ),
            Ok(true)
        );
    }

    // Three-node cycle where `C = B | A` depends on both outer `A` and middle `B` before `B`
    // resolves as inhabited via `Unit`, then `A` revisits `C` in its second field.
    let pair_bc: &[Field<'_>] = &[synthetic::field(Some("b"), 1), synthetic::field(Some("c"), 2)];
    let to_c: &[Field<'_>] = &[synthetic::field(Some("c"), 2)];
    let a3_variants: &[Variant<'_>] =
        &[synthetic::variant("Pair", 0, pair_bc), synthetic::variant("Unit", 1, &[])];
    let b3_variants: &[Variant<'_>] =
        &[synthetic::variant("ViaC", 0, to_c), synthetic::variant("Unit", 1, &[])];
    let c3_variants: &[Variant<'_>] =
        &[synthetic::variant("ViaB", 0, to_b), synthetic::variant("ViaA", 1, to_a)];
    let triple_wires = [
        synthetic::encode(0, &[], &Definition::Variant { variants: a3_variants }),
        synthetic::encode(1, &[], &Definition::Variant { variants: b3_variants }),
        synthetic::encode(2, &[], &Definition::Variant { variants: c3_variants }),
    ];
    let triple_types = types_of(&triple_wires, &[None, None, None]);
    let triple_pos = synthetic::identity(3);
    let triple_table = Table { types: &triple_types, position: &triple_pos };
    let mut triple_memo = inhabited::Memo::with_types(3).unwrap();
    for id in 0..3 {
        assert_eq!(
            inhabited::has_value_with_memo(
                &triple_table,
                synthetic::id(id),
                Depth::ROOT,
                &mut triple_memo,
            ),
            Ok(true)
        );
    }
}

/// Compares the composites `0` and `1`, where `1` has the fields `right` and type `3` is the
/// primitive `third`.
fn recursive_pair_equal(right: &[Field<'_>], third: u8) -> Result<bool, ModelError> {
    let left: &[Field<'_>] =
        &[synthetic::field(Some("next"), 0), synthetic::field(Some("value"), 2)];
    let alternate: &[Field<'_>] =
        &[synthetic::field(Some("next"), 1), synthetic::field(Some("value"), 3)];
    let wires = [
        synthetic::encode(0, &[], &Definition::Composite { fields: left }),
        synthetic::encode(1, &[], &Definition::Composite { fields: right }),
        synthetic::encode(2, &[], &Definition::Primitive { index: synthetic::U8 }),
        synthetic::encode(3, &[], &Definition::Primitive { index: third }),
        synthetic::encode(4, &[], &Definition::Composite { fields: alternate }),
        synthetic::encode(5, &[], &Definition::Primitive { index: synthetic::U8 }),
    ];
    let types = types_of(&wires, &[None, None, Some(1), Some(1), None, Some(1)]);
    let position = synthetic::identity(5);
    let table = Table { types: &types[..5], position: &position };
    equality::equal_definitions(&table, &types[0], &types[1], Depth::ROOT)
}

#[test]
fn recursive_type_equality_checks_every_remaining_field() {
    let right: &[Field<'_>] =
        &[synthetic::field(Some("next"), 1), synthetic::field(Some("value"), 3)];
    for (primitive, equal) in
        [(synthetic::U16, false), (synthetic::I8, false), (synthetic::U8, true)]
    {
        assert_eq!(recursive_pair_equal(right, primitive), Ok(equal));
    }
    let crossed: &[Field<'_>] =
        &[synthetic::field(Some("next"), 4), synthetic::field(Some("value"), 2)];
    assert_eq!(recursive_pair_equal(crossed, synthetic::I8), Ok(false));
    assert_eq!(recursive_pair_equal(crossed, synthetic::U8), Ok(true));
    let unmapped: &[Field<'_>] =
        &[synthetic::field(Some("next"), 1), synthetic::field(Some("value"), 5)];
    assert_eq!(recursive_pair_equal(unmapped, synthetic::U8), Err(ModelError::Malformed));
}

/// Builds the 82-type registry used to exercise ordered depth and compact modes.
fn maximum_cache_registry() -> Registry {
    let mut registry = Registry {
        wires: (0..82)
            .map(|index| {
                synthetic::encode(index, &[], &Definition::Primitive { index: synthetic::U8 })
            })
            .collect(),
        fixed: vec![Some(1); 82],
    };
    registry.set(1, &Definition::Primitive { index: synthetic::U32 }, Some(4));
    registry.set(2, &Definition::Primitive { index: synthetic::BOOL }, Some(1));
    registry.set(3, &Definition::Sequence { ty: 0 }, None);
    for index in 4..7 {
        registry.set(index, &Definition::Compact { ty: index - 4 }, None);
    }
    registry.set(7, &Definition::Array { len: u32::MAX, ty: 8 }, None);
    registry.set(
        8,
        &Definition::Variant {
            variants: &[synthetic::variant("Only", 0, &[synthetic::field(None, 0)])],
        },
        None,
    );
    registry.set(9, &Definition::Array { len: 0, ty: 9 }, Some(0));
    for index in 10..75 {
        let only = [synthetic::field(None, index + 1)];
        registry.set(
            index,
            &Definition::Variant { variants: &[synthetic::variant("Only", 0, &only)] },
            None,
        );
    }
    registry.set(76, &Definition::Tuple { items: &[3, 10] }, None);
    registry.set(77, &Definition::Tuple { items: &[10, 3] }, None);
    registry.set(78, &Definition::Tuple { items: &[12, 3] }, None);
    let wide: &[Field<'_>] = &[synthetic::field(None, 80)];
    let deep: &[Field<'_>] = &[synthetic::field(None, 70)];
    registry.set(
        79,
        &Definition::Variant {
            variants: &[synthetic::variant("Wide", 0, wide), synthetic::variant("Deep", 1, deep)],
        },
        None,
    );
    registry.set(80, &Definition::Array { len: 16, ty: 1 }, Some(64));
    registry.set(
        81,
        &Definition::Variant {
            variants: &[synthetic::variant("Recurse", 0, &[synthetic::field(None, 81)])],
        },
        None,
    );
    registry
}

#[test]
fn compiler_maximum_cache_preserves_ordered_depth_and_compact_modes() {
    let registry = maximum_cache_registry();
    let mut types = types_of(&registry.wires, &registry.fixed);
    types[9].recursive = true;
    types[81].recursive = true;
    let position = synthetic::identity(82);
    let table = Table { types: &types, position: &position };
    let mut memo = vec![None; types.len()];
    for (source, size, visited_depth) in [
        (0, Some(1), 0),
        (4, Some(2), 1),
        (1, Some(4), 0),
        (5, Some(5), 1),
        (12, Some(64), 63),
        (11, Some(65), 64),
        (76, None, 1),
        (78, None, 64),
        (79, Some(65), 6),
        (9, Some(0), 0),
        (81, None, 0),
    ] {
        let actual =
            analysis::max_encoded_size(&table, synthetic::id(source), Depth::ROOT, &mut memo);
        assert_eq!(actual, Ok(MaximumSize { size, visited_depth }), "type {source}");
    }
    assert_eq!(memo[0].map(|cached| cached.size), Some(Some(1)));
}

#[test]
fn decoded_roles_follow_the_definition() {
    let wires = [
        synthetic::encode(0, &[], &Definition::Sequence { ty: 1 }),
        synthetic::encode(1, &[], &Definition::Primitive { index: synthetic::STR }),
        synthetic::encode(
            2,
            &[],
            &Definition::Composite { fields: &[synthetic::field(Some("value"), 3)] },
        ),
        synthetic::encode(3, &[], &Definition::Primitive { index: synthetic::U8 }),
    ];
    let types = types_of(&wires, &[None, None, Some(1), Some(1)]);
    let roles = model(types, synthetic::identity(4));
    assert_eq!(roles.decoded_role(synthetic::id(0)), Ok(DecodedRole::Cursor));
    assert_eq!(roles.type_borrows_encoded(synthetic::id(1)), Ok(true));
    assert_eq!(roles.type_borrows_encoded(synthetic::id(2)), Ok(false));
}

/// Returns an operation with no output whose parameters are `parameters`.
fn fill_operation(parameters: Vec<Parameter<'static>>) -> Operation<'static> {
    Operation {
        name: OperationName { namespace: b"Test", operation: b"Fill" },
        definition: OperationDefinition::Extension { parameters, implicit_version: None },
    }
}

#[test]
fn the_reachability_walk_refuses_more_pending_types_than_its_limit() {
    let mut workspace = vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let full = model::MAX_PENDING_TYPES / construction::MAX_PARAMETERS;
    let filled = vec![Parameter { name: None, ty: synthetic::id(0) }; construction::MAX_PARAMETERS];
    let mut operations: Vec<Operation<'_>> = vec![fill_operation(filled); full];
    let type_count = usize::try_from(metadata.type_count()).unwrap();
    assert_eq!(model::reachable(&metadata, &operations, type_count).err(), None);
    operations.push(fill_operation(vec![Parameter { name: None, ty: synthetic::id(0) }]));
    assert_eq!(
        model::reachable(&metadata, &operations, type_count),
        Err(DeriveError::Growth(GrowError::LimitReached))
    );
}

#[test]
fn child_indices_refuse_a_type_with_more_children_than_their_limit() {
    for (count, refused) in [(model::MAX_CHILDREN, false), (model::MAX_CHILDREN + 1, true)] {
        let items = vec![1_u32; count];
        let wires = [
            synthetic::encode(0, &[], &Definition::Tuple { items: &items }),
            synthetic::encode(1, &[], &Definition::Primitive { index: synthetic::U8 }),
        ];
        let types = types_of(&wires, &[None, Some(1)]);
        let position = synthetic::identity(2);
        let children = model::child_indices(&types, &position);
        let expected =
            if refused { Some(DeriveError::Growth(GrowError::LimitReached)) } else { None };
        assert_eq!(children.err(), expected);
    }
}

#[test]
fn bit_sequence_equality_distinguishes_bit_order() {
    let empty: &[Field<'_>] = &[];
    let wires = [
        synthetic::encode(0, &[], &Definition::Primitive { index: synthetic::U8 }),
        synthetic::encode(
            1,
            &["bitvec", "order", "Lsb0"],
            &Definition::Composite { fields: empty },
        ),
        synthetic::encode(
            2,
            &["bitvec", "order", "Msb0"],
            &Definition::Composite { fields: empty },
        ),
        synthetic::encode(3, &["BitVec"], &Definition::BitSequence { store: 0, order: 1 }),
        synthetic::encode(4, &["BitVec"], &Definition::BitSequence { store: 0, order: 1 }),
        synthetic::encode(5, &["BitVec"], &Definition::BitSequence { store: 0, order: 2 }),
    ];
    let types = types_of(&wires, &[Some(1), Some(0), Some(0), None, None, None]);
    let position = synthetic::identity(6);
    let table = Table { types: &types, position: &position };
    assert_eq!(equality::equal_definitions(&table, &types[3], &types[4], Depth::ROOT), Ok(true));
    assert_eq!(equality::equal_definitions(&table, &types[3], &types[5], Depth::ROOT), Ok(false));
}

/// Depth of the doubling DAG used to guard against exponential traversals.
const DAG_LEVELS: u32 = 40;

#[test]
fn doubling_dag_analyses_run_in_polynomial_time() {
    let mut wires = Vec::new();
    let mut fixed = Vec::new();
    wires.push(synthetic::encode(0, &[], &Definition::Primitive { index: synthetic::U8 }));
    fixed.push(Some(1));
    for level in 1..=DAG_LEVELS {
        let pair = [level - 1, level - 1];
        wires.push(synthetic::encode(level, &[], &Definition::Tuple { items: &pair }));
        fixed.push(None);
    }
    let mirror_base = DAG_LEVELS + 1;
    wires.push(synthetic::encode(
        mirror_base,
        &[],
        &Definition::Primitive { index: synthetic::U8 },
    ));
    fixed.push(Some(1));
    for level in 1..=DAG_LEVELS {
        let pair = [mirror_base + level - 1, mirror_base + level - 1];
        wires.push(synthetic::encode(
            mirror_base + level,
            &[],
            &Definition::Tuple { items: &pair },
        ));
        fixed.push(None);
    }
    let str_id = mirror_base + DAG_LEVELS + 1;
    let empty_str_array = str_id + 1;
    wires.push(synthetic::encode(str_id, &[], &Definition::Primitive { index: synthetic::STR }));
    fixed.push(None);
    wires.push(synthetic::encode(empty_str_array, &[], &Definition::Array { len: 0, ty: str_id }));
    fixed.push(Some(0));
    let count = u32::try_from(wires.len()).unwrap();
    let types = types_of(&wires, &fixed);
    let position = synthetic::identity(count);
    let table = Table { types: &types, position: &position };
    let root = synthetic::id(DAG_LEVELS);
    let mirror = synthetic::id(mirror_base + DAG_LEVELS);
    assert_eq!(inhabited::has_value(&table, root, Depth::ROOT), Ok(true));
    assert_eq!(
        equality::equal_definitions(
            &table,
            &types[usize::try_from(DAG_LEVELS).unwrap()],
            &types[usize::try_from(mirror_base + DAG_LEVELS).unwrap()],
            Depth::ROOT,
        ),
        Ok(true)
    );
    let mut memo = vec![None; types.len()];
    assert_eq!(
        analysis::max_encoded_size(&table, root, Depth::ROOT, &mut memo),
        Err(MaximumError::Overflow)
    );
    let model = Model {
        identity: Identity {
            runtime_name: b"dag",
            metadata_hash: [0; 32],
            spec_version: 1,
            transaction_version: 1,
        },
        operations: Vec::new(),
        types,
        position,
        outer_call: mirror,
    };
    assert_eq!(model.type_borrows_encoded(root), Ok(false));
    assert_eq!(model.type_borrows_encoded(synthetic::id(empty_str_array)), Ok(false));
}

#[test]
fn mark_recursive_handles_doubling_dag_and_cycles() {
    let total = usize::try_from(DAG_LEVELS + 4).unwrap();
    let mut graph = vec![Vec::new(); total];
    for level in 1..=DAG_LEVELS {
        graph[usize::try_from(level).unwrap()] = vec![level - 1, level - 1];
    }
    let self_loop = DAG_LEVELS + 1;
    let cycle_a = DAG_LEVELS + 2;
    let cycle_b = DAG_LEVELS + 3;
    graph[usize::try_from(self_loop).unwrap()] = vec![self_loop];
    graph[usize::try_from(cycle_a).unwrap()] = vec![cycle_b];
    graph[usize::try_from(cycle_b).unwrap()] = vec![cycle_a];
    let mut recursive = vec![false; graph.len()];
    let mut work = RecursionWork::with_vertices(graph.len()).unwrap();
    analysis::mark_recursive(&graph, &mut recursive, &mut work).unwrap();
    let loop_slot = usize::try_from(self_loop).unwrap();
    for &flag in &recursive[..loop_slot] {
        assert!(!flag);
    }
    assert!(recursive[loop_slot]);
    assert!(recursive[usize::try_from(cycle_a).unwrap()]);
    assert!(recursive[usize::try_from(cycle_b).unwrap()]);
}
