//! Structural equality of two type definitions, which decides whether types that share a
//! scale-info path may share one generated declaration.

extern crate alloc;

use alloc::collections::BTreeMap;

use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::variant::Variants;
use bittensor_metadata::registry::{TypeDef, TypeId, TypeIds};

use crate::growth::{self, GrowError};
use crate::model::{self, ModelError, Type};
use crate::table::Table;

/// Steps completed before pair memoization allocates storage, keeping simple walks zero-allocation.
const MEMO_START_STEPS: usize = 32;

/// Maximum compared type pairs memoized within a single equality check.
const MAX_EQUAL_PAIRS: usize = 1 << 16;

/// A pair of types the comparison is inside, and the pairs around it.
#[derive(Debug, Clone, Copy)]
struct Pair<'outer> {
    /// The left type.
    left: TypeId,
    /// The right type.
    right: TypeId,
    /// The recursion level of this pair.
    level: u8,
    /// The pair this one is inside.
    previous: Option<&'outer Self>,
}

/// The result of comparing one pair of definitions.
#[derive(Debug, Clone, Copy)]
struct Outcome {
    /// Whether the definitions are structurally equal.
    equal: bool,
    /// The deepest child edge traversal performed.
    visited_depth: u8,
    /// The deepest active ancestor pair level assumed equal during this subtree, if any.
    anchor: Option<u8>,
}

/// A memoized equality result for one pair of type ids.
#[derive(Debug, Clone, Copy)]
struct Cached {
    /// The deepest child edge traversal performed.
    visited_depth: u8,
    /// The deepest ancestor pair level this result depended on, if any.
    anchor: Option<u8>,
}

/// Bounded pair memoization and cycle-dependent rollback state for one equality check.
#[derive(Debug)]
struct Memo {
    /// Comparison steps started so far.
    steps: usize,
    /// Pairs already proven equal within their recorded depth and anchor.
    equal: BTreeMap<(TypeId, TypeId), Cached>,
    /// Cycle-dependent cache entries to evict when unwinding past their anchor level.
    rollback: Vec<(TypeId, TypeId, u8)>,
}

impl Memo {
    /// An empty memo with no allocated storage.
    const EMPTY: Self = Self { steps: 0, equal: BTreeMap::new(), rollback: Vec::new() };

    /// Evicts any cached entries whose cycle dependency leaves scope at `level`.
    fn unwind(&mut self, level: u8) {
        // Bound: each entry enters `rollback` at most once per insertion.
        while let Some(&(left, right, anchor)) = self.rollback.last() {
            if anchor < level {
                break;
            }
            let _ = self.rollback.pop();
            let _ = self.equal.remove(&(left, right));
        }
    }

    /// Records a proven-equal pair once the walk passes the zero-allocation threshold.
    fn record(
        &mut self,
        left: TypeId,
        right: TypeId,
        visited_depth: u8,
        anchor: Option<u8>,
    ) -> Result<(), ModelError> {
        if self.steps < MEMO_START_STEPS {
            return Ok(());
        }
        let key = (left, right);
        if !self.equal.contains_key(&key) && self.equal.len() >= MAX_EQUAL_PAIRS {
            return Err(ModelError::Growth(GrowError::LimitReached));
        }
        let _ = self.equal.insert(key, Cached { visited_depth, anchor });
        if let Some(level) = anchor {
            growth::push(&mut self.rollback, (left, right, level), MAX_EQUAL_PAIRS)
                .map_err(ModelError::Growth)?;
        }
        Ok(())
    }
}

/// The children of one compared pair.
#[derive(Debug, Clone, Copy)]
struct Walk<'walk, 'model, 'metadata> {
    /// The types the children name.
    types: &'walk Table<'model, 'metadata>,
    /// The budget of the pair.
    depth: Depth,
    /// The pair and those around it.
    ancestors: &'walk Pair<'walk>,
}

impl Walk<'_, '_, '_> {
    /// Compares two variant lists: same length, and per position the same index, name and
    /// fields.
    fn variants(
        &self,
        left: &Variants<'_>,
        right: &Variants<'_>,
        memo: &mut Memo,
    ) -> Result<Outcome, ModelError> {
        if left.len() != right.len() {
            return Ok(Outcome::UNEQUAL);
        }
        let mut combined = Outcome::EQUAL;
        let mut peers = right.iter();
        for variant in left.iter() {
            let variant = variant.map_err(model::unreadable)?;
            let Some(peer) = peers.next() else { return Ok(Outcome::UNEQUAL) };
            let peer = peer.map_err(model::unreadable)?;
            if variant.index != peer.index || variant.name != peer.name {
                return Ok(Outcome::UNEQUAL);
            }
            let fields = self.fields(&variant.fields, &peer.fields, memo)?;
            if !combined.merge_same_level(fields) {
                return Ok(Outcome::UNEQUAL);
            }
        }
        if peers.next().is_some() {
            return Ok(Outcome::UNEQUAL);
        }
        Ok(combined)
    }

    /// Compares two field lists: same length, and per position the same name and an equal type.
    fn fields(
        &self,
        left: &Fields<'_>,
        right: &Fields<'_>,
        memo: &mut Memo,
    ) -> Result<Outcome, ModelError> {
        if left.len() != right.len() {
            return Ok(Outcome::UNEQUAL);
        }
        let mut combined = Outcome::EQUAL;
        let mut peers = right.iter();
        for field in left {
            let field = field.map_err(model::unreadable)?;
            let Some(peer) = peers.next() else { return Ok(Outcome::UNEQUAL) };
            let peer = peer.map_err(model::unreadable)?;
            if field.name != peer.name {
                return Ok(Outcome::UNEQUAL);
            }
            let child = self.ids(field.ty, peer.ty, memo)?;
            if !combined.merge_child(child)? {
                return Ok(Outcome::UNEQUAL);
            }
        }
        if peers.next().is_some() {
            return Ok(Outcome::UNEQUAL);
        }
        Ok(combined)
    }

    /// Compares two tuples: same length, and per position an equal type.
    fn items(
        &self,
        left: &TypeIds<'_>,
        right: &TypeIds<'_>,
        memo: &mut Memo,
    ) -> Result<Outcome, ModelError> {
        if left.len() != right.len() {
            return Ok(Outcome::UNEQUAL);
        }
        let mut combined = Outcome::EQUAL;
        let mut peers = right.iter();
        for item in left {
            let item = item.map_err(model::unreadable)?;
            let Some(peer) = peers.next() else { return Ok(Outcome::UNEQUAL) };
            let child = self.ids(item, peer.map_err(model::unreadable)?, memo)?;
            if !combined.merge_child(child)? {
                return Ok(Outcome::UNEQUAL);
            }
        }
        if peers.next().is_some() {
            return Ok(Outcome::UNEQUAL);
        }
        Ok(combined)
    }

    /// Compares two child types, one level down.
    fn ids(&self, left: TypeId, right: TypeId, memo: &mut Memo) -> Result<Outcome, ModelError> {
        let left_type = self.types.get(left).ok_or(ModelError::Malformed)?;
        let right_type = self.types.get(right).ok_or(ModelError::Malformed)?;
        let mut previous = Some(self.ancestors);
        // Bound: one pair per nesting level, at most the metadata's depth budget.
        while let Some(pair) = previous {
            if pair.left == left && pair.right == right {
                return Ok(Outcome { equal: true, visited_depth: 0, anchor: Some(pair.level) });
            }
            previous = pair.previous;
        }
        let depth = self.depth.descend().map_err(model::too_deep)?;
        equal_at(self.types, left_type, right_type, depth, Some(self.ancestors), memo)
    }
}

impl Outcome {
    /// Equal at this leaf without descending or hitting a cycle.
    const EQUAL: Self = Self { equal: true, visited_depth: 0, anchor: None };

    /// Unequal comparison result.
    const UNEQUAL: Self = Self { equal: false, visited_depth: 0, anchor: None };

    /// Incorporates a child comparison one edge below this node.
    fn merge_child(&mut self, child: Self) -> Result<bool, ModelError> {
        let depth = child.visited_depth.checked_add(1).ok_or(ModelError::NestingTooDeep)?;
        self.visited_depth = self.visited_depth.max(depth);
        self.anchor = max_anchor(self.anchor, child.anchor);
        self.equal = self.equal && child.equal;
        Ok(self.equal)
    }

    /// Incorporates a sibling group whose child depths were already lifted.
    fn merge_same_level(&mut self, other: Self) -> bool {
        self.visited_depth = self.visited_depth.max(other.visited_depth);
        self.anchor = max_anchor(self.anchor, other.anchor);
        self.equal = self.equal && other.equal;
        self.equal
    }
}

/// Returns the deeper of two optional ancestor levels.
fn max_anchor(left: Option<u8>, right: Option<u8>) -> Option<u8> {
    match (left, right) {
        (Some(first), Some(second)) => Some(first.max(second)),
        (Some(only), None) | (None, Some(only)) => Some(only),
        (None, None) => None,
    }
}

/// Returns whether `left` and `right` have equal definitions, comparing children by structure
/// and treating a pair met again inside itself as equal.
pub fn equal_definitions(
    types: &Table<'_, '_>,
    left: &Type<'_>,
    right: &Type<'_>,
    depth: Depth,
) -> Result<bool, ModelError> {
    let mut memo = Memo::EMPTY;
    Ok(equal_at(types, left, right, depth, None, &mut memo)?.equal)
}

/// Compares two definitions inside the pairs `ancestors`.
fn equal_at(
    types: &Table<'_, '_>,
    left: &Type<'_>,
    right: &Type<'_>,
    depth: Depth,
    ancestors: Option<&Pair<'_>>,
    memo: &mut Memo,
) -> Result<Outcome, ModelError> {
    let left_id = left.source.type_id;
    let right_id = right.source.type_id;
    if let Some(&cached) = memo.equal.get(&(left_id, right_id))
        && depth.require(cached.visited_depth).is_ok()
    {
        return Ok(Outcome {
            equal: true,
            visited_depth: cached.visited_depth,
            anchor: cached.anchor,
        });
    }
    if left.fixed_size != right.fixed_size {
        return Ok(Outcome::UNEQUAL);
    }
    memo.steps = memo.steps.saturating_add(1);
    let level = match ancestors {
        Some(pair) => pair.level.checked_add(1).ok_or(ModelError::NestingTooDeep)?,
        None => 0,
    };
    let pair = Pair { left: left_id, right: right_id, level, previous: ancestors };
    let walk = Walk { types, depth, ancestors: &pair };
    let mut outcome = compare_definitions(&walk, left, right, memo)?;
    memo.unwind(level);
    if outcome.equal {
        if outcome.anchor == Some(level) {
            outcome.anchor = None;
        }
        memo.record(left_id, right_id, outcome.visited_depth, outcome.anchor)?;
    }
    Ok(outcome)
}

/// Compares the top-level definitions of `left` and `right` under `walk`.
fn compare_definitions(
    walk: &Walk<'_, '_, '_>,
    left: &Type<'_>,
    right: &Type<'_>,
    memo: &mut Memo,
) -> Result<Outcome, ModelError> {
    match (left.source.type_def, right.source.type_def) {
        (TypeDef::Primitive(value), TypeDef::Primitive(other)) => {
            Ok(if value == other { Outcome::EQUAL } else { Outcome::UNEQUAL })
        }
        (TypeDef::Array { len, ty }, TypeDef::Array { len: other_len, ty: other_ty }) => {
            if len != other_len {
                return Ok(Outcome::UNEQUAL);
            }
            let mut combined = Outcome::EQUAL;
            let _ = combined.merge_child(walk.ids(ty, other_ty, memo)?)?;
            Ok(combined)
        }
        (TypeDef::Composite(value), TypeDef::Composite(other)) => walk.fields(&value, &other, memo),
        (TypeDef::Tuple(value), TypeDef::Tuple(other)) => walk.items(&value, &other, memo),
        (TypeDef::Sequence(value), TypeDef::Sequence(other))
        | (TypeDef::Compact(value), TypeDef::Compact(other)) => {
            let mut combined = Outcome::EQUAL;
            let _ = combined.merge_child(walk.ids(value, other, memo)?)?;
            Ok(combined)
        }
        (TypeDef::BitSequence(value), TypeDef::BitSequence(other)) => {
            let left_order = walk.types.get(value.order_type).ok_or(ModelError::Malformed)?;
            let right_order = walk.types.get(other.order_type).ok_or(ModelError::Malformed)?;
            if left_order.path.last() != right_order.path.last() {
                return Ok(Outcome::UNEQUAL);
            }
            let mut combined = Outcome::EQUAL;
            if !combined.merge_child(walk.ids(value.store_type, other.store_type, memo)?)? {
                return Ok(Outcome::UNEQUAL);
            }
            let _ = combined.merge_child(walk.ids(value.order_type, other.order_type, memo)?)?;
            Ok(combined)
        }
        (TypeDef::Variant(value), TypeDef::Variant(other)) => walk.variants(&value, &other, memo),
        (
            TypeDef::Primitive(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Composite(_)
            | TypeDef::Tuple(_)
            | TypeDef::Sequence(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_)
            | TypeDef::Variant(_),
            _,
        ) => Ok(Outcome::UNEQUAL),
    }
}
