//! Whether a type has a value: a type that can only be built from itself has none.

use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::{TypeDef, TypeId};

use crate::model::{self, ModelError};
use crate::table::Table;
use crate::{cast, growth};

/// Steps completed before memoization allocates storage, keeping simple walks zero-allocation.
const MEMO_START_STEPS: usize = 32;

/// A type the walk is inside, and those around it.
#[derive(Debug, Clone, Copy)]
struct Inside<'outer> {
    /// The type.
    id: TypeId,
    /// The recursion level of this ancestor.
    level: u8,
    /// The type this one is inside.
    previous: Option<&'outer Self>,
}

/// The memoized inhabitation outcome of one model type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cached {
    /// Whether the type has at least one value.
    value: bool,
    /// The deepest child edge traversal performed.
    visited_depth: u8,
    /// Bitmask of active ancestor recursion levels whose cycle produced `value == false`.
    deps: u128,
}

/// Reusable memoization state shared across [`has_value_with_memo`] queries.
#[derive(Debug, Default)]
pub struct Memo {
    /// Steps entered so far across queries using this memo.
    steps: usize,
    /// Cached outcomes indexed by model type position.
    entries: Vec<Option<Cached>>,
    /// Cycle-dependent `(slot, inserted_level)` entries evicted when unwinding below `inserted_level`.
    rollback: Vec<(usize, u8)>,
}

impl Memo {
    /// An empty memo with no allocated storage.
    pub const EMPTY: Self = Self { steps: 0, entries: Vec::new(), rollback: Vec::new() };

    /// Pre-allocates memo storage for `type_count` model types.
    pub fn with_types(type_count: usize) -> Result<Self, ModelError> {
        let mut entries = growth::with_room(type_count, type_count).map_err(ModelError::Growth)?;
        entries.resize(type_count, None);
        Ok(Self { steps: MEMO_START_STEPS, entries, rollback: Vec::new() })
    }

    /// Evicts any cycle-dependent entries cached inside calls deeper than `level`.
    fn unwind(&mut self, level: u8) {
        // Bound: each entry enters `rollback` at most once while live in `entries`.
        while let Some(&(slot, inserted_level)) = self.rollback.last() {
            if inserted_level <= level {
                break;
            }
            let _ = self.rollback.pop();
            if let Some(entry) = self.entries.get_mut(slot) {
                *entry = None;
            }
        }
    }

    /// Stores `outcome` for model `slot` at `level` once the walk passes the zero-allocation
    /// threshold, keeping any existing shallower entry intact.
    fn record(
        &mut self,
        slot: usize,
        level: u8,
        type_count: usize,
        outcome: &Cached,
    ) -> Result<(), ModelError> {
        if self.steps < MEMO_START_STEPS {
            return Ok(());
        }
        if self.entries.is_empty() {
            self.entries = growth::with_room(type_count, type_count).map_err(ModelError::Growth)?;
            self.entries.resize(type_count, None);
        }
        let entry = self.entries.get_mut(slot).ok_or(ModelError::Malformed)?;
        if entry.is_some() {
            return Ok(());
        }
        *entry = Some(*outcome);
        if outcome.deps != 0 {
            growth::push(&mut self.rollback, (slot, level), type_count)
                .map_err(ModelError::Growth)?;
        }
        Ok(())
    }
}

/// Returns whether `id` has a value. A type met again inside itself is taken to have none, so a
/// variant whose every alternative recurses has none, and one with a unit alternative has one.
pub fn has_value(types: &Table<'_, '_>, id: TypeId, depth: Depth) -> Result<bool, ModelError> {
    let mut memo = Memo::EMPTY;
    has_value_with_memo(types, id, depth, &mut memo)
}

/// Returns whether `id` has a value, reusing `memo` across types in the same model.
pub fn has_value_with_memo(
    types: &Table<'_, '_>,
    id: TypeId,
    depth: Depth,
    memo: &mut Memo,
) -> Result<bool, ModelError> {
    Ok(has_value_inside(types, id, depth, None, memo)?.value)
}

/// Returns whether `id` has a value inside the types `ancestors`.
fn has_value_inside(
    types: &Table<'_, '_>,
    id: TypeId,
    depth: Depth,
    ancestors: Option<&Inside<'_>>,
    memo: &mut Memo,
) -> Result<Cached, ModelError> {
    let mut previous = ancestors;
    // Bound: one type per nesting level, at most the metadata's depth budget.
    while let Some(entry) = previous {
        if entry.id == id {
            let bit =
                1_u128.checked_shl(u32::from(entry.level)).ok_or(ModelError::NestingTooDeep)?;
            return Ok(Cached { value: false, visited_depth: 0, deps: bit });
        }
        previous = entry.previous;
    }
    let current =
        if ancestors.is_some() { depth.descend().map_err(model::too_deep)? } else { depth };
    let index = types.index(id).ok_or(ModelError::Malformed)?;
    let slot = cast::widen_u32_to_usize(index);
    if let Some(Some(cached)) = memo.entries.get(slot).copied()
        && current.require(cached.visited_depth).is_ok()
    {
        return Ok(cached);
    }
    memo.steps = memo.steps.saturating_add(1);
    let level = match ancestors {
        Some(entry) => entry.level.checked_add(1).ok_or(ModelError::NestingTooDeep)?,
        None => 0,
    };
    let self_bit = 1_u128.checked_shl(u32::from(level)).ok_or(ModelError::NestingTooDeep)?;
    let inside = Inside { id, level, previous: ancestors };
    let ty = types.types.get(slot).ok_or(ModelError::Malformed)?;
    let mut outcome = definition(types, &ty.source.type_def, current, inside, memo)?;
    memo.unwind(level);
    if outcome.value {
        outcome.deps = 0;
    } else {
        outcome.deps &= !self_bit;
    }
    memo.record(slot, level, types.types.len(), &outcome)?;
    Ok(outcome)
}

/// Evaluates inhabitation for one definition under `inside`.
fn definition(
    types: &Table<'_, '_>,
    definition: &TypeDef<'_>,
    current: Depth,
    inside: Inside<'_>,
    memo: &mut Memo,
) -> Result<Cached, ModelError> {
    match *definition {
        TypeDef::Primitive(_)
        | TypeDef::Sequence(_)
        | TypeDef::BitSequence(_)
        | TypeDef::Array { len: 0, ty: _ } => Ok(Cached { value: true, visited_depth: 0, deps: 0 }),
        TypeDef::Compact(inner) | TypeDef::Array { len: _, ty: inner } => {
            lift_child(&has_value_inside(types, inner, current, Some(&inside), memo)?)
        }
        TypeDef::Composite(fields) => {
            let mut visited_depth: u8 = 0;
            for field in &fields {
                let id = field.map_err(model::unreadable)?.ty;
                let child =
                    lift_child(&has_value_inside(types, id, current, Some(&inside), memo)?)?;
                visited_depth = visited_depth.max(child.visited_depth);
                if !child.value {
                    return Ok(Cached { value: false, visited_depth, deps: child.deps });
                }
            }
            Ok(Cached { value: true, visited_depth, deps: 0 })
        }
        TypeDef::Tuple(items) => {
            let mut visited_depth: u8 = 0;
            for item in &items {
                let id = item.map_err(model::unreadable)?;
                let child =
                    lift_child(&has_value_inside(types, id, current, Some(&inside), memo)?)?;
                visited_depth = visited_depth.max(child.visited_depth);
                if !child.value {
                    return Ok(Cached { value: false, visited_depth, deps: child.deps });
                }
            }
            Ok(Cached { value: true, visited_depth, deps: 0 })
        }
        TypeDef::Variant(variants) => variant(types, &variants, current, inside, memo),
    }
}

/// Evaluates inhabitation across the alternatives of one variant.
fn variant(
    types: &Table<'_, '_>,
    variants: &bittensor_metadata::registry::variant::Variants<'_>,
    current: Depth,
    inside: Inside<'_>,
    memo: &mut Memo,
) -> Result<Cached, ModelError> {
    let mut visited_depth: u8 = 0;
    let mut deps: u128 = 0;
    for variant in variants.iter() {
        let mut inhabited = true;
        for field in &variant.map_err(model::unreadable)?.fields {
            let field = field.map_err(model::unreadable)?;
            if !inhabited {
                continue;
            }
            let child =
                lift_child(&has_value_inside(types, field.ty, current, Some(&inside), memo)?)?;
            visited_depth = visited_depth.max(child.visited_depth);
            if !child.value {
                inhabited = false;
                deps |= child.deps;
            }
        }
        if inhabited {
            return Ok(Cached { value: true, visited_depth, deps: 0 });
        }
    }
    Ok(Cached { value: false, visited_depth, deps })
}

/// Adds one edge level to a child's visited depth.
fn lift_child(child: &Cached) -> Result<Cached, ModelError> {
    let visited_depth = child.visited_depth.checked_add(1).ok_or(ModelError::NestingTooDeep)?;
    Ok(Cached { value: child.value, visited_depth, deps: child.deps })
}
