//! Whether the type graph below a type reaches another, without a value to follow.

use crate::cast;
use crate::decode::open::Metadata;
use crate::decode::reachability::Reachability;
use crate::decode::resolve::TypeTables;
use crate::depth::{self, Depth};
use crate::proof::GenerateError;
use crate::registry::{TypeId, TypeKind};
use crate::value::walk::HitSet;

/// Levels of the type graph [`contains_type`] follows.
const GRAPH_LEVELS: usize = cast::widen_u8_to_usize(depth::MAX_TYPE_NESTING) + 1;

/// Frame kind: no remaining children.
const KIND_DONE: u8 = 0;

/// Frame kind: one direct child (`offset` holds the child type id).
const KIND_SINGLE: u8 = 1;

/// Frame kind: indexed composite fields or tuple items in `TypeTables::children`.
const KIND_CHILDREN: u8 = 2;

/// Frame kind: indexed variant fields in `TypeTables::variant_children`.
const KIND_VARIANT_CHILDREN: u8 = 3;

/// Compact per-level cursor over one type's direct children in the workspace tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GraphFrame {
    /// Child type id (`KIND_SINGLE`) or next index in `children` / `variant_children`.
    offset: u32,
    /// Remaining children to emit.
    remaining: u32,
}

impl GraphFrame {
    /// Empty frame.
    const EMPTY: Self = Self { offset: 0, remaining: 0 };
}

/// Whether the graph walk collects all reachable types or searches for one target.
enum GraphMode<'hits> {
    /// Records every reachable type into `hits`.
    Collect(&'hits mut HitSet),
    /// Returns `true` as soon as `target` is reached.
    Find(TypeId),
}

/// Outcome of consulting precomputed zero-reachability bit sets for a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StaticResult {
    /// `Find` mode matched the target statically.
    Found,
    /// Node's full reachable set was handled statically; no descent needed.
    Handled,
    /// Must descend into the node's children dynamically.
    Descend,
}

/// Records every type reachable in the type graph below `root` into `hits`, matching the cycle
/// and depth semantics of [`contains_type`].
pub(crate) fn collect_types(
    metadata: &Metadata<'_>,
    root: TypeId,
    hits: &mut HitSet,
) -> Result<(), GenerateError> {
    hits.record_type(root);
    let mut path = [TypeId::new(0); GRAPH_LEVELS];
    let _: bool = walk(metadata, root, &mut path, Depth::ROOT, &mut GraphMode::Collect(hits))?;
    Ok(())
}

/// Returns whether the type graph below `root` reaches `target`, not following a type into
/// itself.
pub(crate) fn contains_type(
    metadata: &Metadata<'_>,
    root: TypeId,
    target: TypeId,
) -> Result<bool, GenerateError> {
    if root == target {
        return Ok(true);
    }
    contains_below(metadata, root, target, &mut [TypeId::new(0); GRAPH_LEVELS], Depth::ROOT)
}

/// Returns whether the type graph below `current`, which is not `target` and not on its own
/// path, reaches `target`, with `path` holding the types above `current`, one per level of
/// `start_depth`.
fn contains_below(
    metadata: &Metadata<'_>,
    current: TypeId,
    target: TypeId,
    path: &mut [TypeId; GRAPH_LEVELS],
    start_depth: Depth,
) -> Result<bool, GenerateError> {
    walk(metadata, current, path, start_depth, &mut GraphMode::Find(target))
}

/// Walks the type graph below `current` from `start_depth` using compact indexed frames.
fn walk(
    metadata: &Metadata<'_>,
    current: TypeId,
    path: &mut [TypeId; GRAPH_LEVELS],
    start_depth: Depth,
    mode: &mut GraphMode<'_>,
) -> Result<bool, GenerateError> {
    let types = metadata.view().type_tables().map_err(GenerateError::query)?;
    let reach = metadata.view().reachability().map_err(GenerateError::query)?;
    match static_shortcut(&types, &reach, current, start_depth, mode)? {
        StaticResult::Found => return Ok(true),
        StaticResult::Handled => return Ok(false),
        StaticResult::Descend => {}
    }
    let start_level = usize::from(start_depth.level());
    let mut frames = [GraphFrame::EMPTY; GRAPH_LEVELS];
    let mut kinds = [KIND_DONE; GRAPH_LEVELS];
    let (first_frame, first_kind) = frame_for(&types, current)?;
    if first_kind == KIND_DONE {
        return Ok(false);
    }
    *path.get_mut(start_level).ok_or(GenerateError::NestingTooDeep)? = current;
    *frames.get_mut(start_level).ok_or(GenerateError::NestingTooDeep)? = first_frame;
    *kinds.get_mut(start_level).ok_or(GenerateError::NestingTooDeep)? = first_kind;
    let mut depth = start_depth;
    // Bound: each pass advances one indexed child, pushes up to `GRAPH_LEVELS`, or pops to `start_level`.
    loop {
        let level = usize::from(depth.level());
        let (Some(frame), Some(&kind)) = (frames.get_mut(level), kinds.get(level)) else {
            return Err(GenerateError::Malformed);
        };
        let Some(child) = next_child(&types, frame, kind)? else {
            if level == start_level {
                return Ok(false);
            }
            let Some(parent) = depth.level().checked_sub(1) else { return Ok(false) };
            depth = Depth::try_from_level(parent).map_err(GenerateError::depth)?;
            continue;
        };
        match mode {
            GraphMode::Collect(hits) => hits.record_type(child),
            GraphMode::Find(target) if child == *target => return Ok(true),
            GraphMode::Find(_) => {}
        }
        if path.get(..=level).ok_or(GenerateError::Malformed)?.contains(&child) {
            continue;
        }
        let below = depth.descend().map_err(GenerateError::depth)?;
        match static_shortcut(&types, &reach, child, below, mode)? {
            StaticResult::Found => return Ok(true),
            StaticResult::Handled => continue,
            StaticResult::Descend => {}
        }
        let (next_frame, next_kind) = frame_for(&types, child)?;
        if next_kind == KIND_DONE {
            continue;
        }
        let next_level = usize::from(below.level());
        *path.get_mut(next_level).ok_or(GenerateError::NestingTooDeep)? = child;
        *frames.get_mut(next_level).ok_or(GenerateError::NestingTooDeep)? = next_frame;
        *kinds.get_mut(next_level).ok_or(GenerateError::NestingTooDeep)? = next_kind;
        depth = below;
    }
}

/// Checks whether precomputed static reachability resolves `ty` at `depth`.
fn static_shortcut(
    types: &TypeTables<'_>,
    reach: &Reachability<'_>,
    ty: TypeId,
    depth: Depth,
    mode: &mut GraphMode<'_>,
) -> Result<StaticResult, GenerateError> {
    match mode {
        GraphMode::Collect(hits) => {
            if let Some(bits) =
                reach.static_contains_bits(types, ty, depth).map_err(GenerateError::query)?
            {
                hits.record_type_bits(bits);
                return Ok(StaticResult::Handled);
            }
            Ok(StaticResult::Descend)
        }
        GraphMode::Find(target) => {
            match reach.static_contains(types, ty, *target, depth).map_err(GenerateError::query)? {
                Some(true) => Ok(StaticResult::Found),
                Some(false) => Ok(StaticResult::Handled),
                None => Ok(StaticResult::Descend),
            }
        }
    }
}

/// Builds the compact child frame of `ty` from `types`.
fn frame_for(types: &TypeTables<'_>, ty: TypeId) -> Result<(GraphFrame, u8), GenerateError> {
    let index = types.index(ty).map_err(GenerateError::query)?;
    let summary = types.summary(index).map_err(GenerateError::view)?;
    match summary.kind {
        TypeKind::Primitive | TypeKind::Compact | TypeKind::BitSequence => {
            Ok((GraphFrame::EMPTY, KIND_DONE))
        }
        TypeKind::Sequence => {
            let child = types.summary_type_id(summary.data0).map_err(GenerateError::view)?;
            Ok((GraphFrame { offset: child.get(), remaining: 1 }, KIND_SINGLE))
        }
        TypeKind::Array => {
            let child = types.summary_type_id(summary.data1).map_err(GenerateError::view)?;
            Ok((GraphFrame { offset: child.get(), remaining: 1 }, KIND_SINGLE))
        }
        TypeKind::Composite | TypeKind::Tuple => {
            if summary.data0 == 0 {
                return Ok((GraphFrame::EMPTY, KIND_DONE));
            }
            Ok((GraphFrame { offset: summary.data1, remaining: summary.data0 }, KIND_CHILDREN))
        }
        TypeKind::Variant => {
            let count = types.variant_child_count(&summary).map_err(GenerateError::view)?;
            if count == 0 {
                return Ok((GraphFrame::EMPTY, KIND_DONE));
            }
            let Ok(start) = u32::try_from(summary.data2) else {
                return Err(GenerateError::Malformed);
            };
            Ok((GraphFrame { offset: start, remaining: count }, KIND_VARIANT_CHILDREN))
        }
    }
}

/// Returns the next direct child from `frame`, advancing it in place.
fn next_child(
    types: &TypeTables<'_>,
    frame: &mut GraphFrame,
    kind: u8,
) -> Result<Option<TypeId>, GenerateError> {
    if frame.remaining == 0 {
        return Ok(None);
    }
    match kind {
        KIND_DONE => Ok(None),
        KIND_SINGLE => {
            frame.remaining = 0;
            Ok(Some(TypeId::new(frame.offset)))
        }
        KIND_CHILDREN => {
            let index = cast::widen_u32_to_usize(frame.offset);
            frame.offset = frame.offset.checked_add(1).ok_or(GenerateError::Malformed)?;
            frame.remaining = frame.remaining.saturating_sub(1);
            let child = types.child_type_at(index).map_err(GenerateError::view)?;
            Ok(Some(types.summary_type_id(child.get()).map_err(GenerateError::view)?))
        }
        KIND_VARIANT_CHILDREN => {
            let index = cast::widen_u32_to_usize(frame.offset);
            frame.offset = frame.offset.checked_add(1).ok_or(GenerateError::Malformed)?;
            frame.remaining = frame.remaining.saturating_sub(1);
            let child = types.variant_child_type_at(index).map_err(GenerateError::view)?;
            Ok(Some(types.summary_type_id(child.get()).map_err(GenerateError::view)?))
        }
        _ => Err(GenerateError::Malformed),
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::compact;

    use super::*;
    use crate::decode::census;
    use crate::registry::portable;

    /// Bytes of the metadata prefix and version ahead of the type registry.
    const HEADER_BYTES: usize = 5;

    /// Which way a membership ladder joins its rungs.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Form {
        /// Each rung a tuple of the next twice.
        Doubling,
        /// Each rung an array of two of the next.
        Array,
        /// The first rungs join out of order.
        Indexed,
        /// The first rung an empty array, the last a `u8`.
        Bounded,
    }

    /// Which child of the cycle-and-depth ladder's middle tuple comes first.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Order {
        /// The child that leads to the target in three steps.
        ShallowFirst,
        /// The child that leads to the target past the depth limit.
        DeepFirst,
    }

    /// Returns `count` plus `offset`.
    fn added(count: usize, offset: usize) -> usize {
        count.checked_add(offset).unwrap()
    }

    /// Appends the compact encoding of `value`.
    fn push_compact(value: usize, output: &mut Vec<u8>) {
        let value = u128::try_from(value).unwrap();
        let mut encoded = [0_u8; compact::MAX_ENCODED_BYTES];
        let written = compact::encode_into(value, &mut encoded).unwrap();
        output.extend_from_slice(&encoded[..written]);
    }

    /// Returns the type count of the pinned metadata and where its types start and end.
    fn registry() -> [usize; 3] {
        let (count, types) =
            compact::decode::<u32>(&subtensor_metadata::METADATA[HEADER_BYTES..]).unwrap();
        let mut rest = types;
        for _ in 0..count {
            (_, rest) = portable::decode_portable_type(rest, count).unwrap();
        }
        let types_at = subtensor_metadata::METADATA.len().checked_sub(types.len()).unwrap();
        let pallets_at = subtensor_metadata::METADATA.len().checked_sub(rest.len()).unwrap();
        [usize::try_from(count).unwrap(), types_at, pallets_at]
    }

    /// Returns the pinned metadata with `definitions` added after its last type, each with no
    /// path, no parameters and no documentation.
    fn with_added_types(definitions: &[Vec<u8>]) -> Vec<u8> {
        let [count, types_at, pallets_at] = registry();
        let mut output = Vec::from(&subtensor_metadata::METADATA[..HEADER_BYTES]);
        push_compact(added(count, definitions.len()), &mut output);
        output.extend_from_slice(&subtensor_metadata::METADATA[types_at..pallets_at]);
        for (index, definition) in definitions.iter().enumerate() {
            push_compact(added(count, index), &mut output);
            output.extend_from_slice(&[0, 0]);
            output.extend_from_slice(definition);
            output.push(0);
        }
        output.extend_from_slice(&subtensor_metadata::METADATA[pallets_at..]);
        output
    }

    /// Returns an array of `len` elements of type `element`.
    fn array(len: u32, element: usize) -> Vec<u8> {
        let mut output = Vec::from([3_u8]);
        output.extend_from_slice(&len.to_le_bytes());
        push_compact(element, &mut output);
        output
    }

    /// Returns `prefix` followed by the compact encoding of every id of `ids`.
    fn definition(prefix: &[u8], ids: &[usize]) -> Vec<u8> {
        let mut output = Vec::from(prefix);
        for &id in ids {
            push_compact(id, &mut output);
        }
        output
    }

    /// Returns rung `index` of a ladder of `form` whose first rung is type `count`.
    fn rung(count: usize, index: usize, form: Form) -> Vec<u8> {
        let next = added(count, added(index, 1));
        match (form, index) {
            (Form::Array, _) => array(2, next),
            (Form::Bounded, 0) => array(0, next),
            (Form::Indexed, 0) => definition(&[4, 8], &[added(count, 1), added(count, 2)]),
            (Form::Indexed, 1 | 2) => definition(&[4, 8], &[added(count, 3), added(count, 3)]),
            (Form::Doubling | Form::Bounded | Form::Indexed, _) => {
                definition(&[4, 8], &[next, next])
            }
        }
    }

    /// Walks from `current` looking for `target` with `depth` copies of `fill` on the path above
    /// it.
    fn query(
        metadata: &Metadata<'_>,
        current: usize,
        target: TypeId,
        fill: TypeId,
        depth: u8,
    ) -> Result<bool, GenerateError> {
        if id(current) == target {
            return Ok(true);
        }
        let mut path = [fill; GRAPH_LEVELS];
        if path[..usize::from(depth)].contains(&id(current)) {
            return Ok(false);
        }
        let level = Depth::try_from_level(depth).map_err(GenerateError::depth)?;
        contains_below(metadata, id(current), target, &mut path, level)
    }

    /// Returns the type id `index`.
    fn id(index: usize) -> TypeId {
        TypeId::new(u32::try_from(index).unwrap())
    }

    /// Returns the workspace `bytes` opens in.
    fn workspace(bytes: &[u8]) -> Vec<u8> {
        alloc::vec![0_u8; census::workspace_len(bytes).unwrap()]
    }

    /// Checks the walk from the root of a ladder of `levels` rungs of `form`.
    fn check_ladder(levels: usize, form: Form) {
        let [count, _, _] = registry();
        let mut definitions: Vec<Vec<u8>> =
            (0..levels).map(|index| rung(count, index, form)).collect();
        definitions.push(if form == Form::Bounded { Vec::from([5, 3]) } else { Vec::from([4, 0]) });
        let bytes = with_added_types(&definitions);
        let mut work = workspace(&bytes);
        let metadata = Metadata::init(&bytes, &mut work).unwrap();
        let absent = metadata.extrinsic().unwrap().header.signature_ty;
        let terminal = id(added(count, levels));
        assert_eq!(query(&metadata, count, terminal, absent, 0), Ok(true));
        assert_eq!(query(&metadata, count, absent, absent, 0), Ok(false));
    }

    /// Checks the walk of the cycle-and-depth ladder with its middle tuple in `order`.
    fn check_depth_order(order: Order) {
        let [count, _, _] = registry();
        let deep_first = order == Order::DeepFirst;
        let (first, second) = if deep_first { (2, 3) } else { (3, 2) };
        let definitions = [
            array(0, added(count, 1)),
            definition(&[4, 8], &[added(count, first), added(count, second)]),
            definition(&[4, 4], &[added(count, 4)]),
            Vec::from([5, 3]),
            Vec::from([5, 4]),
        ];
        let bytes = with_added_types(&definitions);
        let mut work = workspace(&bytes);
        let metadata = Metadata::init(&bytes, &mut work).unwrap();
        let target = id(added(count, 3));
        let absent = metadata.extrinsic().unwrap().header.signature_ty;
        let expected = if deep_first { Err(GenerateError::NestingTooDeep) } else { Ok(true) };
        assert_eq!(query(&metadata, count, target, absent, 62), expected);
        let too_deep = query(&metadata, count, absent, absent, 63);
        assert_eq!(too_deep, Err(GenerateError::NestingTooDeep));
        assert_eq!(query(&metadata, count, id(count), id(count), 65), Ok(true));
        assert_eq!(query(&metadata, count, target, id(count), 65), Ok(false));
        let full = query(&metadata, count, target, absent, 65);
        assert_eq!(full, Err(GenerateError::NestingTooDeep));
    }

    #[test]
    fn proof_static_membership_preserves_indexed_joins_and_array_boundaries() {
        for levels in [4_usize, 6, 8] {
            for form in [Form::Doubling, Form::Array, Form::Indexed, Form::Bounded] {
                check_ladder(levels, form);
            }
        }
    }

    #[test]
    fn proof_static_membership_preserves_target_cycle_and_depth_order() {
        check_depth_order(Order::ShallowFirst);
        check_depth_order(Order::DeepFirst);
        let [count, _, _] = registry();
        let definitions = [array(0, added(count, 1)), definition(&[2], &[count])];
        let bytes = with_added_types(&definitions);
        let mut work = workspace(&bytes);
        let metadata = Metadata::init(&bytes, &mut work).unwrap();
        let absent = metadata.extrinsic().unwrap().header.signature_ty;
        assert_eq!(query(&metadata, count, absent, absent, 0), Ok(false));
    }

    #[test]
    fn contains_type_walks_depth_64_iteratively_and_rejects_depth_65() {
        let [count, _, _] = registry();
        // Chain of 65 single-element tuples: node 0 -> node 1 -> ... -> node 64 -> node 65 (u8).
        let mut definitions: Vec<Vec<u8>> =
            (0_usize..65).map(|step| definition(&[4, 4], &[added(count, step + 1)])).collect();
        definitions.push(Vec::from([5, 3])); // node 65: u8
        let bytes = with_added_types(&definitions);
        let mut work = workspace(&bytes);
        let metadata = Metadata::init(&bytes, &mut work).unwrap();
        let absent = metadata.extrinsic().unwrap().header.signature_ty;
        // Depth 64 from node 1 reaches node 65 (u8) at depth 64 -> Ok(true), absent -> Ok(false).
        assert_eq!(contains_type(&metadata, id(added(count, 1)), id(added(count, 65))), Ok(true));
        assert_eq!(contains_type(&metadata, id(added(count, 1)), absent), Ok(false));
        // Depth 65 from node 0: direct child at depth 65 matches target, while absent exceeds depth 64.
        assert_eq!(contains_type(&metadata, id(count), id(added(count, 65))), Ok(true));
        assert_eq!(contains_type(&metadata, id(count), absent), Err(GenerateError::NestingTooDeep));
    }
}
