//! Whether the type graph below a type reaches another, without a value to follow.

use core::array;

use crate::cast;
use crate::decode::open::Metadata;
use crate::depth::{self, Depth};
use crate::proof::GenerateError;
use crate::registry::field::Field;
use crate::registry::sequence::CountedIter;
use crate::registry::variant::VariantIter;
use crate::registry::{TypeDef, TypeId};
use crate::value::walk::HitSet;

/// Levels of the type graph [`contains_type`] follows.
const GRAPH_LEVELS: usize = cast::widen_u8_to_usize(depth::MAX_TYPE_NESTING) + 1;

/// The children of one type of the type graph still to visit.
enum GraphChildren<'bytes> {
    /// None.
    Done,
    /// One child.
    Single(Option<TypeId>),
    /// The items of a tuple.
    Items(CountedIter<'bytes, TypeId>),
    /// The fields of a composite.
    Fields(CountedIter<'bytes, Field<'bytes>>),
    /// The fields of every variant of an enum.
    Variants {
        /// The variants after the current one.
        variants: VariantIter<'bytes>,
        /// The fields of the current variant.
        fields: Option<CountedIter<'bytes, Field<'bytes>>>,
    },
}

impl<'bytes> GraphChildren<'bytes> {
    /// Returns the children of a definition.
    const fn of(definition: &TypeDef<'bytes>) -> Self {
        match *definition {
            TypeDef::Primitive(_) | TypeDef::Compact(_) | TypeDef::BitSequence(_) => Self::Done,
            TypeDef::Sequence(child) | TypeDef::Array { len: _, ty: child } => {
                Self::Single(Some(child))
            }
            TypeDef::Tuple(items) => Self::Items(items.iter()),
            TypeDef::Composite(fields) => Self::Fields(fields.iter()),
            TypeDef::Variant(variants) => {
                Self::Variants { variants: variants.iter(), fields: None }
            }
        }
    }

    /// Returns the next child.
    fn next_child(&mut self) -> Result<Option<TypeId>, GenerateError> {
        match self {
            Self::Done => Ok(None),
            Self::Single(child) => Ok(child.take()),
            Self::Items(items) => items.next().transpose().map_err(GenerateError::view),
            Self::Fields(fields) => {
                let field = fields.next().transpose().map_err(GenerateError::view)?;
                Ok(field.map(|found| found.ty))
            }
            Self::Variants { variants, fields } => next_variant_field(variants, fields),
        }
    }
}

/// Records every type reachable in the type graph below `root` into `hits`, matching the cycle
/// and depth semantics of [`contains_type`].
pub(crate) fn collect_types(
    metadata: &Metadata<'_>,
    root: TypeId,
    hits: &mut HitSet,
) -> Result<(), GenerateError> {
    hits.record_type(root);
    if let Some(bits) =
        metadata.static_contains_bits(root, Depth::ROOT).map_err(GenerateError::query)?
    {
        hits.record_type_bits(bits);
        return Ok(());
    }
    let mut path = [TypeId::new(0); GRAPH_LEVELS];
    let mut stack: [GraphChildren<'_>; GRAPH_LEVELS] = array::from_fn(|_| GraphChildren::Done);
    let definition = metadata.resolve_definition(root).map_err(GenerateError::query)?;
    path[0] = root;
    stack[0] = GraphChildren::of(&definition);
    let mut depth = Depth::ROOT;
    // Bound: each pass advances a child iterator, pushes up to `GRAPH_LEVELS`, or pops down to 0.
    loop {
        let level = usize::from(depth.level());
        let next = stack.get_mut(level).ok_or(GenerateError::Malformed)?.next_child()?;
        let Some(child) = next else {
            let Some(parent) = depth.level().checked_sub(1) else { return Ok(()) };
            depth = Depth::try_from_level(parent).map_err(GenerateError::depth)?;
            continue;
        };
        hits.record_type(child);
        if path.get(..=level).ok_or(GenerateError::Malformed)?.contains(&child) {
            continue;
        }
        let below = depth.descend().map_err(GenerateError::depth)?;
        if let Some(bits) =
            metadata.static_contains_bits(child, below).map_err(GenerateError::query)?
        {
            hits.record_type_bits(bits);
            continue;
        }
        let next_level = usize::from(below.level());
        let next_def = metadata.resolve_definition(child).map_err(GenerateError::query)?;
        let Some(path_slot) = path.get_mut(next_level) else {
            return Err(GenerateError::NestingTooDeep);
        };
        *path_slot = child;
        let Some(frame_slot) = stack.get_mut(next_level) else {
            return Err(GenerateError::NestingTooDeep);
        };
        *frame_slot = GraphChildren::of(&next_def);
        depth = below;
    }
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
    if let Some(found) =
        metadata.static_contains(current, target, start_depth).map_err(GenerateError::query)?
    {
        return Ok(found);
    }
    let start_level = usize::from(start_depth.level());
    let mut stack: [GraphChildren<'_>; GRAPH_LEVELS] = array::from_fn(|_| GraphChildren::Done);
    let definition = metadata.resolve_definition(current).map_err(GenerateError::query)?;
    let Some(first_path) = path.get_mut(start_level) else {
        return Err(GenerateError::NestingTooDeep);
    };
    *first_path = current;
    let Some(first_frame) = stack.get_mut(start_level) else {
        return Err(GenerateError::NestingTooDeep);
    };
    *first_frame = GraphChildren::of(&definition);
    let mut depth = start_depth;
    // Bound: each pass advances a child iterator, pushes up to `GRAPH_LEVELS`, or pops to `start_level`.
    loop {
        let level = usize::from(depth.level());
        let next = stack.get_mut(level).ok_or(GenerateError::Malformed)?.next_child()?;
        let Some(child) = next else {
            if level == start_level {
                return Ok(false);
            }
            let Some(parent) = depth.level().checked_sub(1) else { return Ok(false) };
            depth = Depth::try_from_level(parent).map_err(GenerateError::depth)?;
            continue;
        };
        if child == target {
            return Ok(true);
        }
        let visited = path.get(..=level).ok_or(GenerateError::Malformed)?.contains(&child);
        if visited {
            continue;
        }
        let below = depth.descend().map_err(GenerateError::depth)?;
        if let Some(found) =
            metadata.static_contains(child, target, below).map_err(GenerateError::query)?
        {
            if found {
                return Ok(true);
            }
            continue;
        }
        let next_level = usize::from(below.level());
        let next_def = metadata.resolve_definition(child).map_err(GenerateError::query)?;
        let Some(path_slot) = path.get_mut(next_level) else {
            return Err(GenerateError::NestingTooDeep);
        };
        *path_slot = child;
        let Some(frame_slot) = stack.get_mut(next_level) else {
            return Err(GenerateError::NestingTooDeep);
        };
        *frame_slot = GraphChildren::of(&next_def);
        depth = below;
    }
}

/// Returns the type of the next field of the current variant, moving to the next variant when
/// the current one has none left.
fn next_variant_field<'bytes>(
    variants: &mut VariantIter<'bytes>,
    fields: &mut Option<CountedIter<'bytes, Field<'bytes>>>,
) -> Result<Option<TypeId>, GenerateError> {
    // Bound: each pass either returns one field or advances `variants` by one variant.
    loop {
        if let Some(field) = fields.as_mut().and_then(Iterator::next) {
            return Ok(Some(field.map_err(GenerateError::view)?.ty));
        }
        let Some(variant) = variants.next() else { return Ok(None) };
        *fields = Some(variant.map_err(GenerateError::view)?.fields.iter());
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use scale::compact;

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
