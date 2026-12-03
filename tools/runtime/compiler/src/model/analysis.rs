//! The analyses of a type graph the generated interface is built from: each type's children,
//! whether it contains itself, and the largest size it encodes to.

use metadata::depth::{Depth, DepthError};
use metadata::registry::variant::Variants;
use metadata::registry::wire::ViewError;
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::cast;
use crate::model::{self, ModelError};
use crate::table::Table;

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

/// Appends the type ids a definition names, in field and variant order, to `children`.
pub fn definition_children(
    definition: &TypeDef<'_>,
    children: &mut Vec<TypeId>,
) -> Result<(), ModelError> {
    match *definition {
        TypeDef::Composite(fields) => {
            for field in &fields {
                children.push(field.map_err(model::unreadable)?.ty);
            }
        }
        TypeDef::Variant(variants) => {
            for variant in variants.iter() {
                for field in &variant.map_err(model::unreadable)?.fields {
                    children.push(field.map_err(model::unreadable)?.ty);
                }
            }
        }
        TypeDef::Sequence(child)
        | TypeDef::Compact(child)
        | TypeDef::Array { len: _, ty: child } => {
            children.push(child);
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                children.push(item.map_err(model::unreadable)?);
            }
        }
        TypeDef::BitSequence(bits) => {
            children.push(bits.store_type);
            children.push(bits.order_type);
        }
        TypeDef::Primitive(_) => {}
    }
    Ok(())
}

/// Returns whether the type at `root` reaches itself.
///
/// `children` holds the model indices of each type's children. `visited` holds one stamp per type and `work` room for every type; both
/// are reused across roots, since each root stamps with its own generation.
pub fn type_recursive(
    children: &[Vec<u32>],
    root: u32,
    visited: &mut [u32],
    work: &mut Vec<u32>,
) -> Result<bool, ModelError> {
    let Some(generation) = root.checked_add(1) else { return Err(ModelError::Malformed) };
    work.clear();
    work.push(root);
    *visited.get_mut(cast::widen_u32_to_usize(root)).ok_or(ModelError::Malformed)? = generation;
    // Bound: each type enters `work` at most once per generation.
    while let Some(current) = work.pop() {
        let edges = children.get(cast::widen_u32_to_usize(current)).ok_or(ModelError::Malformed)?;
        for &child in edges {
            if child == root {
                return Ok(true);
            }
            let stamp =
                visited.get_mut(cast::widen_u32_to_usize(child)).ok_or(ModelError::Malformed)?;
            if *stamp != generation {
                *stamp = generation;
                work.push(child);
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
