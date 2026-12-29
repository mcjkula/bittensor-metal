//! The analyses of a type graph the generated interface is built from: each type's children,
//! whether it contains itself, and the largest size it encodes to.

use bittensor_metadata::depth::{Depth, DepthError};
use bittensor_metadata::registry::variant::Variants;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::model::{self, ModelError};
use crate::table::Table;
use crate::{cast, growth};

/// Largest compact encoding of a `u8`.
const COMPACT_U8_BYTES: u32 = 2;
/// Largest compact encoding of a `u16`.
const COMPACT_U16_BYTES: u32 = 4;
/// Largest compact encoding of a `u32`.
const COMPACT_U32_BYTES: u32 = 5;
/// Largest compact encoding of a `u64`.
const COMPACT_U64_BYTES: u32 = 9;
/// Largest compact encoding of a `u128`.
const COMPACT_U128_BYTES: u32 = 17;

/// Reasons the largest encoded size of a type is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaximumError {
    /// A type is unreadable, names no type of the model, or is a compact of no integer.
    Malformed,
    /// The walk nests deeper than its budget.
    NestingTooDeep,
    /// The size does not fit in 32 bits.
    Overflow,
}

/// The largest encoded size of a type and the depth its walk reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaximumSize {
    /// The size, or `None` when it is unbounded.
    pub size: Option<u32>,
    /// The levels below the type that the walk entered.
    pub visited_depth: u8,
}

/// The running sum and depth of a definition's children.
#[derive(Debug, Clone, Copy)]
struct Children {
    /// The deepest child walk, plus one.
    visited_depth: u8,
    /// The sum so far, or `None` once a child is unbounded.
    total: Option<u32>,
}

impl Children {
    /// Adds one child, which ends the sum once it is unbounded.
    fn add(&mut self, child: MaximumSize) -> Result<(), MaximumError> {
        self.visited_depth = self.visited_depth.max(deeper(child.visited_depth)?);
        let Some(total) = self.total else { return Ok(()) };
        self.total = match child.size {
            Some(size) => Some(total.checked_add(size).ok_or(MaximumError::Overflow)?),
            None => None,
        };
        Ok(())
    }
}

/// A type as the maximum walk reads it: its definition, its fixed size and its recursion.
#[derive(Debug, Clone, Copy)]
pub struct Sized<'metadata> {
    /// The definition.
    pub definition: TypeDef<'metadata>,
    /// The encoded size, when every value has the same one.
    pub fixed_size: Option<u32>,
    /// Whether the type contains itself.
    pub recursive: bool,
    /// The slot of the type in the memo.
    pub slot: usize,
}

/// The types a maximum walk reads.
pub trait SizedTypes<'metadata> {
    /// Returns the type `id`, or `None` when there is none.
    fn sized(&self, id: TypeId) -> Option<Sized<'metadata>>;
}

impl<'metadata> SizedTypes<'metadata> for Table<'_, 'metadata> {
    fn sized(&self, id: TypeId) -> Option<Sized<'metadata>> {
        let ty = self.get(id)?;
        Some(Sized {
            definition: ty.source.type_def,
            fixed_size: ty.fixed_size,
            recursive: ty.recursive,
            slot: cast::widen_u32_to_usize(id.get()),
        })
    }
}

/// Appends the type ids a definition names, in field and variant order, to `children`, bounded
/// by [`model::MAX_CHILDREN`].
pub fn definition_children(
    definition: &TypeDef<'_>,
    children: &mut Vec<TypeId>,
) -> Result<(), ModelError> {
    definition_children_bounded(definition, children, model::MAX_CHILDREN)
}

/// Appends the type ids a definition names, in field and variant order, to `children`, bounded
/// by `limit`.
pub(crate) fn definition_children_bounded(
    definition: &TypeDef<'_>,
    children: &mut Vec<TypeId>,
    limit: usize,
) -> Result<(), ModelError> {
    match *definition {
        TypeDef::Composite(fields) => {
            for field in &fields {
                let child = field.map_err(model::unreadable)?.ty;
                growth::push(children, child, limit).map_err(ModelError::Growth)?;
            }
        }
        TypeDef::Variant(variants) => {
            for variant in variants.iter() {
                for field in &variant.map_err(model::unreadable)?.fields {
                    let child = field.map_err(model::unreadable)?.ty;
                    growth::push(children, child, limit).map_err(ModelError::Growth)?;
                }
            }
        }
        TypeDef::Sequence(child)
        | TypeDef::Compact(child)
        | TypeDef::Array { len: _, ty: child } => {
            growth::push(children, child, limit).map_err(ModelError::Growth)?;
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                let child = item.map_err(model::unreadable)?;
                growth::push(children, child, limit).map_err(ModelError::Growth)?;
            }
        }
        TypeDef::BitSequence(bits) => {
            growth::push(children, bits.store_type, limit).map_err(ModelError::Growth)?;
            growth::push(children, bits.order_type, limit).map_err(ModelError::Growth)?;
        }
        TypeDef::Primitive(_) => {}
    }
    Ok(())
}

/// Reusable scratch buffers for finding every recursive vertex with Tarjan's algorithm.
#[derive(Debug, Default)]
pub struct RecursionWork {
    /// 1-based discovery index per vertex (`0` means unvisited).
    index: Vec<u32>,
    /// Lowest discovery index reachable from each vertex on the active stack.
    lowlink: Vec<u32>,
    /// Whether each vertex currently sits on `stack`.
    on_stack: Vec<bool>,
    /// Active component stack.
    stack: Vec<u32>,
    /// Explicit DFS call frames as `(vertex, next_edge_index)`.
    frames: Vec<(u32, usize)>,
}

impl RecursionWork {
    /// Allocates capacity for `count` vertices so repeated walks allocate nothing.
    pub fn with_vertices(count: usize) -> Result<Self, ModelError> {
        Ok(Self {
            index: growth::with_room(count, count).map_err(ModelError::Growth)?,
            lowlink: growth::with_room(count, count).map_err(ModelError::Growth)?,
            on_stack: growth::with_room(count, count).map_err(ModelError::Growth)?,
            stack: growth::with_room(count, count).map_err(ModelError::Growth)?,
            frames: growth::with_room(count, count).map_err(ModelError::Growth)?,
        })
    }

    /// Resets all scratch buffers for a graph of `count` vertices.
    fn reset(&mut self, count: usize) -> Result<(), ModelError> {
        self.index.clear();
        self.lowlink.clear();
        self.on_stack.clear();
        self.stack.clear();
        self.frames.clear();
        if self.index.capacity() < count {
            self.index = growth::with_room(count, count).map_err(ModelError::Growth)?;
        }
        if self.lowlink.capacity() < count {
            self.lowlink = growth::with_room(count, count).map_err(ModelError::Growth)?;
        }
        if self.on_stack.capacity() < count {
            self.on_stack = growth::with_room(count, count).map_err(ModelError::Growth)?;
        }
        self.index.resize(count, 0);
        self.lowlink.resize(count, 0);
        self.on_stack.resize(count, false);
        Ok(())
    }

    /// Marks `vertex` discovered and pushes its DFS frame.
    fn discover(&mut self, vertex: u32, next_id: &mut u32, count: usize) -> Result<(), ModelError> {
        let slot = cast::widen_u32_to_usize(vertex);
        let id = *next_id;
        *next_id = id.checked_add(1).ok_or(ModelError::Malformed)?;
        *self.index.get_mut(slot).ok_or(ModelError::Malformed)? = id;
        *self.lowlink.get_mut(slot).ok_or(ModelError::Malformed)? = id;
        *self.on_stack.get_mut(slot).ok_or(ModelError::Malformed)? = true;
        growth::push(&mut self.stack, vertex, count).map_err(ModelError::Growth)?;
        growth::push(&mut self.frames, (vertex, 0), count).map_err(ModelError::Growth)
    }

    /// Pops one strongly connected component rooted at `root`, marking multi-node SCCs recursive.
    fn finish_component(&mut self, root: u32, recursive: &mut [bool]) -> Result<(), ModelError> {
        let first = self.stack.pop().ok_or(ModelError::Malformed)?;
        *self.on_stack.get_mut(cast::widen_u32_to_usize(first)).ok_or(ModelError::Malformed)? =
            false;
        if first == root {
            return Ok(());
        }
        *recursive.get_mut(cast::widen_u32_to_usize(first)).ok_or(ModelError::Malformed)? = true;
        // Bound: each vertex leaves `stack` at most once across the entire walk.
        while let Some(member) = self.stack.pop() {
            let slot = cast::widen_u32_to_usize(member);
            *self.on_stack.get_mut(slot).ok_or(ModelError::Malformed)? = false;
            *recursive.get_mut(slot).ok_or(ModelError::Malformed)? = true;
            if member == root {
                return Ok(());
            }
        }
        Err(ModelError::Malformed)
    }
}

/// Marks every vertex in `children` that reaches itself via one or more edges.
pub fn mark_recursive(
    children: &[Vec<u32>],
    recursive: &mut [bool],
    work: &mut RecursionWork,
) -> Result<(), ModelError> {
    let count = children.len();
    if recursive.len() != count {
        return Err(ModelError::Malformed);
    }
    recursive.fill(false);
    work.reset(count)?;
    let mut next_id: u32 = 1;
    for start in 0..count {
        if *work.index.get(start).ok_or(ModelError::Malformed)? != 0 {
            continue;
        }
        let start_vertex = u32::try_from(start).map_err(|_overflow| ModelError::Malformed)?;
        work.discover(start_vertex, &mut next_id, count)?;
        // Bound: each vertex is pushed to `frames` once and each edge is inspected once.
        while let Some(&(vertex, edge_pos)) = work.frames.last() {
            step_tarjan(children, recursive, work, &mut next_id, vertex, edge_pos)?;
        }
    }
    Ok(())
}

/// Advances one iterative Tarjan DFS frame for `vertex` at `edge_pos`.
fn step_tarjan(
    children: &[Vec<u32>],
    recursive: &mut [bool],
    work: &mut RecursionWork,
    next_id: &mut u32,
    vertex: u32,
    edge_pos: usize,
) -> Result<(), ModelError> {
    let slot = cast::widen_u32_to_usize(vertex);
    let edges = children.get(slot).ok_or(ModelError::Malformed)?;
    if let Some(&child) = edges.get(edge_pos) {
        if let Some(frame) = work.frames.last_mut() {
            frame.1 = edge_pos.saturating_add(1);
        }
        if child == vertex {
            *recursive.get_mut(slot).ok_or(ModelError::Malformed)? = true;
        }
        let child_slot = cast::widen_u32_to_usize(child);
        let child_index = *work.index.get(child_slot).ok_or(ModelError::Malformed)?;
        if child_index == 0 {
            work.discover(child, next_id, children.len())?;
        } else if *work.on_stack.get(child_slot).ok_or(ModelError::Malformed)? {
            let current = work.lowlink.get_mut(slot).ok_or(ModelError::Malformed)?;
            *current = (*current).min(child_index);
        }
        return Ok(());
    }
    let _ = work.frames.pop();
    let vertex_lowlink = *work.lowlink.get(slot).ok_or(ModelError::Malformed)?;
    let vertex_index = *work.index.get(slot).ok_or(ModelError::Malformed)?;
    if vertex_lowlink == vertex_index {
        work.finish_component(vertex, recursive)?;
    }
    if let Some(&(parent, _)) = work.frames.last() {
        let parent_slot = cast::widen_u32_to_usize(parent);
        let parent_lowlink = work.lowlink.get_mut(parent_slot).ok_or(ModelError::Malformed)?;
        *parent_lowlink = (*parent_lowlink).min(vertex_lowlink);
    }
    Ok(())
}

/// Returns whether `start` reaches itself through one or more edges of `children`, reusing the
/// caller's `visited` stamps and `work` stack.
pub fn type_recursive(
    children: &[Vec<u32>],
    start: u32,
    visited: &mut [u32],
    work: &mut Vec<u32>,
) -> Result<bool, ModelError> {
    if visited.len() != children.len() {
        return Err(ModelError::Malformed);
    }
    let stamp = start.checked_add(1).ok_or(ModelError::Malformed)?;
    work.clear();
    let start_slot = cast::widen_u32_to_usize(start);
    let initial = children.get(start_slot).ok_or(ModelError::Malformed)?;
    for &child in initial {
        if child == start {
            return Ok(true);
        }
        let child_slot = cast::widen_u32_to_usize(child);
        let mark = visited.get_mut(child_slot).ok_or(ModelError::Malformed)?;
        if *mark != stamp {
            *mark = stamp;
            growth::push(work, child, children.len()).map_err(ModelError::Growth)?;
        }
    }
    // Bound: each non-start vertex is marked with `stamp` and pushed to `work` at most once.
    while let Some(node) = work.pop() {
        let slot = cast::widen_u32_to_usize(node);
        let next = children.get(slot).ok_or(ModelError::Malformed)?;
        for &child in next {
            if child == start {
                return Ok(true);
            }
            let child_slot = cast::widen_u32_to_usize(child);
            let mark = visited.get_mut(child_slot).ok_or(ModelError::Malformed)?;
            if *mark != stamp {
                *mark = stamp;
                growth::push(work, child, children.len()).map_err(ModelError::Growth)?;
            }
        }
    }
    Ok(false)
}

/// Returns the largest encoded size of `id` within `depth`, caching each result in `memo` by
/// its slot. A cached result is reused when its walk fits the budget left.
pub fn max_encoded_size<'metadata, S: SizedTypes<'metadata>>(
    source: &S,
    id: TypeId,
    depth: Depth,
    memo: &mut [Option<MaximumSize>],
) -> Result<MaximumSize, MaximumError> {
    let ty = source.sized(id).ok_or(MaximumError::Malformed)?;
    let cached = memo.get(ty.slot).ok_or(MaximumError::Malformed)?;
    match *cached {
        Some(cached) if depth.require(cached.visited_depth).is_ok() => return Ok(cached),
        Some(_) | None => {}
    }
    let result = match ty.fixed_size {
        Some(size) => MaximumSize { size: Some(size), visited_depth: 0 },
        None if ty.recursive => MaximumSize { size: None, visited_depth: 0 },
        None => definition_maximum(source, &ty.definition, depth, memo)?,
    };
    *memo.get_mut(ty.slot).ok_or(MaximumError::Malformed)? = Some(result);
    Ok(result)
}

/// Returns the largest encoded size of a definition that has no fixed size.
fn definition_maximum<'metadata, S: SizedTypes<'metadata>>(
    source: &S,
    definition: &TypeDef<'metadata>,
    depth: Depth,
    memo: &mut [Option<MaximumSize>],
) -> Result<MaximumSize, MaximumError> {
    let below = depth.descend().map_err(maximum_too_deep);
    let mut walk = Children { visited_depth: 0, total: Some(0) };
    match *definition {
        TypeDef::Primitive(_) | TypeDef::Sequence(_) | TypeDef::BitSequence(_) => {
            return Ok(MaximumSize { size: None, visited_depth: 0 });
        }
        TypeDef::Compact(child) => {
            let (size, visited) = compact_maximum(source, child, below?)?;
            return Ok(MaximumSize { size: Some(size), visited_depth: deeper(visited)? });
        }
        TypeDef::Array { len, ty: child } => {
            let child = max_encoded_size(source, child, below?, memo)?;
            let visited_depth = deeper(child.visited_depth)?;
            let size = child.size.map(|size| size.checked_mul(len).ok_or(MaximumError::Overflow));
            return Ok(MaximumSize { size: size.transpose()?, visited_depth });
        }
        TypeDef::Composite(fields) => {
            for field in &fields {
                let field = field.map_err(unread)?;
                walk.add(max_encoded_size(source, field.ty, below?, memo)?)?;
                if walk.total.is_none() {
                    break;
                }
            }
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                walk.add(max_encoded_size(source, item.map_err(unread)?, below?, memo)?)?;
                if walk.total.is_none() {
                    break;
                }
            }
        }
        TypeDef::Variant(variants) => {
            return variant_maximum(source, &variants, depth, memo);
        }
    }
    Ok(MaximumSize { size: walk.total, visited_depth: walk.visited_depth })
}

/// Returns the largest encoded size of an enum: its index byte and its largest variant.
fn variant_maximum<'metadata, S: SizedTypes<'metadata>>(
    source: &S,
    variants: &Variants<'metadata>,
    depth: Depth,
    memo: &mut [Option<MaximumSize>],
) -> Result<MaximumSize, MaximumError> {
    let mut maximum: Option<u32> = None;
    let mut visited_depth: u8 = 0;
    for variant in variants.iter() {
        let mut walk = Children { visited_depth, total: Some(1) };
        for field in &variant.map_err(unread)?.fields {
            let field = field.map_err(unread)?;
            let below = depth.descend().map_err(maximum_too_deep)?;
            walk.add(max_encoded_size(source, field.ty, below, memo)?)?;
            if walk.total.is_none() {
                return Ok(MaximumSize { size: None, visited_depth: walk.visited_depth });
            }
        }
        visited_depth = walk.visited_depth;
        let size = walk.total.ok_or(MaximumError::Malformed)?;
        maximum = Some(match maximum {
            Some(current) => current.max(size),
            None => size,
        });
    }
    Ok(MaximumSize { size: maximum, visited_depth })
}

/// Returns the largest encoding of a compact of `id`, and the depth its walk reached.
fn compact_maximum<'metadata, S: SizedTypes<'metadata>>(
    source: &S,
    id: TypeId,
    depth: Depth,
) -> Result<(u32, u8), MaximumError> {
    let ty = source.sized(id).ok_or(MaximumError::Malformed)?;
    match ty.definition {
        TypeDef::Primitive(Primitive::U8) => Ok((COMPACT_U8_BYTES, 0)),
        TypeDef::Primitive(Primitive::U16) => Ok((COMPACT_U16_BYTES, 0)),
        TypeDef::Primitive(Primitive::U32) => Ok((COMPACT_U32_BYTES, 0)),
        TypeDef::Primitive(Primitive::U64) => Ok((COMPACT_U64_BYTES, 0)),
        TypeDef::Primitive(Primitive::U128) => Ok((COMPACT_U128_BYTES, 0)),
        TypeDef::Composite(fields) => {
            let mut iterator = fields.iter();
            let Some(field) = iterator.next() else { return Ok((0, 0)) };
            let field = field.map_err(unread)?;
            if iterator.next().is_some() {
                return Err(MaximumError::Malformed);
            }
            let below = depth.descend().map_err(maximum_too_deep)?;
            let (size, visited) = compact_maximum(source, field.ty, below)?;
            Ok((size, deeper(visited)?))
        }
        TypeDef::Tuple(items) => {
            let mut iterator = items.iter();
            let Some(item) = iterator.next() else { return Ok((0, 0)) };
            let item = item.map_err(unread)?;
            if iterator.next().is_some() {
                return Err(MaximumError::Malformed);
            }
            let below = depth.descend().map_err(maximum_too_deep)?;
            let (size, visited) = compact_maximum(source, item, below)?;
            Ok((size, deeper(visited)?))
        }
        TypeDef::Primitive(_)
        | TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Err(MaximumError::Malformed),
    }
}

/// Returns a child walk's depth seen from its parent.
fn deeper(visited_depth: u8) -> Result<u8, MaximumError> {
    visited_depth.checked_add(1).ok_or(MaximumError::Overflow)
}

/// Maps an unreadable type to a malformed maximum.
const fn unread(_: ViewError) -> MaximumError {
    MaximumError::Malformed
}

/// Maps an exhausted budget to its maximum error.
const fn maximum_too_deep(_: DepthError) -> MaximumError {
    MaximumError::NestingTooDeep
}
