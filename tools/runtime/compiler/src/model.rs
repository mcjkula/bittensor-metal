//! The one language-neutral model of a runtime: its reachable operations, their scale-info
//! types and the layout facts every generated target reads.

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::depth::{self, Depth, DepthError};
use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{PortableType, Primitive, TypeDef, TypeId, TypeIds};

use crate::cast;
use crate::growth::{self, GrowError};
use crate::model::analysis::{MaximumError, MaximumSize, RecursionWork};
use crate::model::construction::ConstructionError;
use crate::model::operation::Operation;
use crate::table::Table;

pub mod analysis;
pub mod construction;
pub mod equality;
pub mod inhabited;
pub mod operation;
pub mod paths;
#[cfg(test)]
pub(crate) mod tests;

/// Most type ids the reachability walk holds pending at once.
pub const MAX_PENDING_TYPES: usize = 1 << 20;

/// Most children one type names.
pub const MAX_CHILDREN: usize = 1 << 16;

/// Bytes of the BLAKE2b-256 digest that binds generated code to its exact metadata.
pub const METADATA_HASH_BYTES: usize = 32;

/// Bytes of a storage key prefix: the two `Twox128` digests of pallet and entry.
pub const STORAGE_PREFIX_BYTES: usize = 32;

/// Number of signature schemes a signed extrinsic carries a tag for.
pub const SIGNATURE_SCHEMES: usize = 3;

/// Reasons a question about the model has no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    /// A table of the walk did not grow; the inner error says why.
    Growth(GrowError),
    /// A type id names no type of the model, or a type's bytes are unreadable.
    Malformed,
    /// A walk over the types nests deeper than the metadata allows.
    NestingTooDeep,
}

/// Reasons the model of a metadata is not derived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeriveError {
    /// The operations are not read; the inner error says why.
    Construction(ConstructionError),
    /// A collection of the derivation did not grow; the inner error says why.
    Growth(GrowError),
    /// The metadata has no type, no operation, no runtime name, or an outer call of fixed size.
    Malformed,
    /// A largest encoded size is unknown; the inner error says why.
    Maximum(MaximumError),
    /// A walk over the types failed; the inner error says why.
    Model(ModelError),
    /// The metadata does not answer a lookup; the inner error says why.
    Query(QueryError),
}

/// The runtime identity every generated file is bound to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity<'metadata> {
    /// The runtime's `spec_name`.
    pub runtime_name: &'metadata [u8],
    /// The BLAKE2b-256 digest of the exact metadata bytes.
    pub metadata_hash: [u8; METADATA_HASH_BYTES],
    /// The runtime's spec version.
    pub spec_version: u32,
    /// The runtime's transaction version.
    pub transaction_version: u32,
}

/// Steps completed before `borrows_at_depth` allocates memo storage.
const BORROW_MEMO_START_STEPS: usize = 32;

/// Cached borrow-analysis result for one model type.
#[derive(Debug, Clone, Copy)]
struct Borrowed {
    /// Whether decoding the type borrows its input bytes.
    borrows: bool,
    /// The deepest child edge traversal performed.
    visited_depth: u8,
}

/// Lazy memo table for [`Model::borrows_at_depth`].
#[derive(Debug)]
struct BorrowMemo {
    /// Steps entered so far.
    steps: usize,
    /// Cached outcomes indexed by model type position.
    entries: Vec<Option<Borrowed>>,
}

impl BorrowMemo {
    /// An empty memo with no allocated storage.
    const EMPTY: Self = Self { steps: 0, entries: Vec::new() };

    /// Stores `result` for model `slot` once the walk passes the zero-allocation threshold.
    fn record(
        &mut self,
        slot: usize,
        type_count: usize,
        result: Borrowed,
    ) -> Result<(), ModelError> {
        if self.steps < BORROW_MEMO_START_STEPS {
            return Ok(());
        }
        if self.entries.is_empty() {
            self.entries = growth::with_room(type_count, type_count).map_err(ModelError::Growth)?;
            self.entries.resize(type_count, None);
        }
        *self.entries.get_mut(slot).ok_or(ModelError::Malformed)? = Some(result);
        Ok(())
    }
}

/// Who owns the spelling of a scale-info path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathOwnership {
    /// The path is absent, or scale-info reused it for unequal definitions, so no generated
    /// declaration owns it.
    Anonymous,
    /// An equal definition with a lower id owns the path.
    Alias,
    /// The type owns its path.
    Owner,
}

/// How a decoded value of a type reaches its caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodedRole {
    /// A sequence cursor.
    Cursor,
    /// A value that owns every byte it holds.
    Value,
    /// A view that borrows the encoded bytes.
    View,
}

/// One reachable type: its scale-info source and its facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type<'metadata> {
    /// The decoded portable type. Its definition borrows the metadata.
    pub source: PortableType<'metadata>,
    /// The path segments, copied once from the source.
    pub path: Vec<&'metadata [u8]>,
    /// The encoded size, when every value has the same one.
    pub fixed_size: Option<u32>,
    /// The largest encoded size, when it is bounded.
    pub max_size: Option<u32>,
    /// Whether the type contains itself.
    pub recursive: bool,
    /// Whether the type has a value.
    pub inhabited: bool,
    /// Whether an operation's parameter reaches the type.
    pub reachable_from_input: bool,
    /// Who owns the spelling of the path.
    pub path_ownership: PathOwnership,
}

const _: () =
    assert!(size_of::<Type<'_>>() == 160, "one portable type, its path and derived facts");

impl Type<'_> {
    /// Returns whether the type owns a path that is not empty.
    pub const fn has_path(&self) -> bool {
        matches!(self.path_ownership, PathOwnership::Owner) && !self.path.is_empty()
    }
}

/// A model type and its index.
#[derive(Debug, Clone, Copy)]
pub struct TypeEntry<'model, 'metadata> {
    /// The index in [`Model::types`].
    pub index: u32,
    /// The type.
    pub value: &'model Type<'metadata>,
}

/// The reachable runtime: its identity, operations and types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model<'metadata> {
    /// The identity.
    pub identity: Identity<'metadata>,
    /// The operations, in metadata order.
    pub operations: Vec<Operation<'metadata>>,
    /// The reachable types, in type id order.
    pub types: Vec<Type<'metadata>>,
    /// The model index of each metadata type id, or `None` when the type is unreachable.
    pub position: Vec<Option<u32>>,
    /// The runtime's outer call type.
    pub outer_call: TypeId,
}

impl<'metadata> Model<'metadata> {
    /// Returns the types with the position of each metadata type id.
    pub fn table(&self) -> Table<'_, 'metadata> {
        Table { types: &self.types, position: &self.position }
    }

    /// Returns the model index of `id`.
    pub fn type_index(&self, id: TypeId) -> Option<u32> {
        self.table().index(id)
    }

    /// Returns the type `id`.
    pub fn type_by_id(&self, id: TypeId) -> Option<&Type<'metadata>> {
        self.table().get(id)
    }

    /// Returns the type `id`, or [`ModelError::Malformed`] when the model does not hold it.
    pub fn require(&self, id: TypeId) -> Result<&Type<'metadata>, ModelError> {
        self.type_by_id(id).ok_or(ModelError::Malformed)
    }

    /// Returns the type that owns the path of `id`: itself, or the equal type it aliases.
    pub fn path_owner(&self, id: TypeId) -> Option<TypeEntry<'_, 'metadata>> {
        let index = self.type_index(id)?;
        let ty = self.types.get(cast::widen_u32_to_usize(index))?;
        match ty.path_ownership {
            PathOwnership::Owner if !ty.path.is_empty() => Some(TypeEntry { index, value: ty }),
            PathOwnership::Owner | PathOwnership::Anonymous => None,
            PathOwnership::Alias => {
                let (found, candidate) = self
                    .types
                    .iter()
                    .enumerate()
                    .find(|(_, candidate)| candidate.has_path() && candidate.path == ty.path)?;
                Some(TypeEntry { index: u32::try_from(found).ok()?, value: candidate })
            }
        }
    }

    /// Returns the canonical type of `id`: its path owner when it aliases one, otherwise itself.
    pub fn canonical_type(&self, id: TypeId) -> Option<TypeEntry<'_, 'metadata>> {
        if let Some(owner) = self.path_owner(id) {
            return Some(owner);
        }
        let index = self.type_index(id)?;
        let value = self.types.get(cast::widen_u32_to_usize(index))?;
        Some(TypeEntry { index, value })
    }

    /// Returns the canonical type id of `id`: its path owner's id when it aliases one, else `id`.
    pub fn canonical_id(&self, id: TypeId) -> TypeId {
        match self.path_owner(id) {
            Some(owner) => owner.value.source.type_id,
            None => id,
        }
    }

    /// Returns whether an operation's parameter reaches `id`.
    pub fn type_reachable_from_input(&self, id: TypeId) -> Result<bool, ModelError> {
        Ok(self.require(id)?.reachable_from_input)
    }

    /// Returns whether a value of `id` occupies at least one byte.
    pub fn type_carries_data(&self, id: TypeId) -> Result<bool, ModelError> {
        Ok(self.require(id)?.fixed_size != Some(0))
    }

    /// Returns whether a decoded value of `id` borrows its encoded bytes.
    pub fn type_borrows_encoded(&self, id: TypeId) -> Result<bool, ModelError> {
        let mut memo = BorrowMemo::EMPTY;
        Ok(self.borrows_at_depth(id, Depth::ROOT, &mut memo)?.borrows)
    }

    /// Returns how a decoded value of `id` reaches its caller.
    pub fn decoded_role(&self, id: TypeId) -> Result<DecodedRole, ModelError> {
        match self.require(id)?.source.type_def {
            TypeDef::Sequence(_) | TypeDef::Array { len: _, ty: _ } => Ok(DecodedRole::Cursor),
            TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => {
                if self.type_borrows_encoded(id)? {
                    Ok(DecodedRole::View)
                } else {
                    Ok(DecodedRole::Value)
                }
            }
        }
    }

    /// Returns the static nesting depth (in child edges) inside a zero-sized type `id`, capped at
    /// `MAX_TYPE_NESTING + 1`, matching `bittensor_metadata::decode::analysis`.
    pub fn zero_depth(&self, id: TypeId) -> Result<u8, ModelError> {
        self.zero_depth_at(id, Depth::ROOT)
    }

    /// Returns the maximum [`Self::zero_depth`] among omitted (zero-sized) fields of `fields`, or
    /// `None` when `fields` contains no omitted zero-sized field.
    pub fn omitted_fields_depth(&self, fields: &Fields<'_>) -> Result<Option<u8>, ModelError> {
        let mut max_omitted: Option<u8> = None;
        for field in fields {
            let field = field.map_err(unreadable)?;
            if !self.type_carries_data(field.ty)? {
                let child = self.zero_depth(field.ty)?;
                max_omitted = Some(match max_omitted {
                    Some(previous) => previous.max(child),
                    None => child,
                });
            }
        }
        Ok(max_omitted)
    }

    /// Returns the maximum [`Self::zero_depth`] among omitted (zero-sized) items of `items`, or
    /// `None` when `items` contains no omitted zero-sized item.
    pub fn omitted_items_depth(&self, items: &TypeIds<'_>) -> Result<Option<u8>, ModelError> {
        let mut max_omitted: Option<u8> = None;
        for item in items {
            let item = item.map_err(unreadable)?;
            if !self.type_carries_data(item)? {
                let child = self.zero_depth(item)?;
                max_omitted = Some(match max_omitted {
                    Some(previous) => previous.max(child),
                    None => child,
                });
            }
        }
        Ok(max_omitted)
    }

    /// Returns whether a decoded value of `id` borrows its encoded bytes, within `depth`.
    fn borrows_at_depth(
        &self,
        id: TypeId,
        depth: Depth,
        memo: &mut BorrowMemo,
    ) -> Result<Borrowed, ModelError> {
        let index = self.type_index(id).ok_or(ModelError::Malformed)?;
        let slot = cast::widen_u32_to_usize(index);
        if let Some(Some(cached)) = memo.entries.get(slot).copied()
            && depth.require(cached.visited_depth).is_ok()
        {
            return Ok(cached);
        }
        let ty = self.types.get(slot).ok_or(ModelError::Malformed)?;
        if ty.recursive {
            return Ok(Borrowed { borrows: true, visited_depth: 0 });
        }
        memo.steps = memo.steps.saturating_add(1);
        let result = match ty.source.type_def {
            TypeDef::Primitive(primitive) => {
                Borrowed { borrows: primitive == Primitive::Str, visited_depth: 0 }
            }
            TypeDef::Sequence(_) | TypeDef::BitSequence(_) => {
                Borrowed { borrows: true, visited_depth: 0 }
            }
            TypeDef::Array { len: 0, ty: _ } => Borrowed { borrows: false, visited_depth: 0 },
            TypeDef::Compact(child) | TypeDef::Array { len: _, ty: child } => lift_borrowed(
                self.borrows_at_depth(child, depth.descend().map_err(too_deep)?, memo)?,
            )?,
            TypeDef::Composite(fields) => self.fields_borrow(&fields, depth, memo)?,
            TypeDef::Tuple(items) => {
                let mut visited_depth: u8 = 0;
                let mut borrows = false;
                for item in &items {
                    let item = item.map_err(unreadable)?;
                    let child = lift_borrowed(self.borrows_at_depth(
                        item,
                        depth.descend().map_err(too_deep)?,
                        memo,
                    )?)?;
                    visited_depth = visited_depth.max(child.visited_depth);
                    if child.borrows {
                        borrows = true;
                        break;
                    }
                }
                Borrowed { borrows, visited_depth }
            }
            TypeDef::Variant(variants) => {
                let mut visited_depth: u8 = 0;
                let mut borrows = false;
                for variant in variants.iter() {
                    let child =
                        self.fields_borrow(&variant.map_err(unreadable)?.fields, depth, memo)?;
                    visited_depth = visited_depth.max(child.visited_depth);
                    if child.borrows {
                        borrows = true;
                        break;
                    }
                }
                Borrowed { borrows, visited_depth }
            }
        };
        memo.record(slot, self.types.len(), result)?;
        Ok(result)
    }

    /// Returns whether a field of `fields`, one level below `depth`, borrows encoded bytes.
    fn fields_borrow(
        &self,
        fields: &Fields<'_>,
        depth: Depth,
        memo: &mut BorrowMemo,
    ) -> Result<Borrowed, ModelError> {
        let mut visited_depth: u8 = 0;
        for field in fields {
            let field = field.map_err(unreadable)?;
            let child = lift_borrowed(self.borrows_at_depth(
                field.ty,
                depth.descend().map_err(too_deep)?,
                memo,
            )?)?;
            visited_depth = visited_depth.max(child.visited_depth);
            if child.borrows {
                return Ok(Borrowed { borrows: true, visited_depth });
            }
        }
        Ok(Borrowed { borrows: false, visited_depth })
    }

    /// Recursive worker for [`Self::zero_depth`], bounded by `depth`.
    fn zero_depth_at(&self, id: TypeId, depth: Depth) -> Result<u8, ModelError> {
        let cap = depth::MAX_TYPE_NESTING.saturating_add(1);
        let ty = self.type_by_id(id).ok_or(ModelError::Malformed)?;
        if ty.fixed_size != Some(0) {
            return Ok(0);
        }
        let Ok(next) = depth.descend() else { return Ok(cap) };
        match ty.source.type_def {
            TypeDef::Primitive(_)
            | TypeDef::Sequence(_)
            | TypeDef::BitSequence(_)
            | TypeDef::Array { len: 0, ty: _ }
            | TypeDef::Variant(_) => Ok(0),
            TypeDef::Array { len: _, ty: elem } | TypeDef::Compact(elem) => {
                Ok(self.zero_depth_at(elem, next)?.saturating_add(1).min(cap))
            }
            TypeDef::Composite(fields) => {
                let mut deepest: u8 = 0;
                for field in &fields {
                    let field = field.map_err(unreadable)?;
                    let child = self.zero_depth_at(field.ty, next)?.saturating_add(1).min(cap);
                    deepest = deepest.max(child);
                }
                Ok(deepest)
            }
            TypeDef::Tuple(items) => {
                let mut deepest: u8 = 0;
                for item in &items {
                    let item = item.map_err(unreadable)?;
                    let child = self.zero_depth_at(item, next)?.saturating_add(1).min(cap);
                    deepest = deepest.max(child);
                }
                Ok(deepest)
            }
        }
    }
}

/// Adds one edge level to a child's visited depth.
fn lift_borrowed(child: Borrowed) -> Result<Borrowed, ModelError> {
    let visited_depth = child.visited_depth.checked_add(1).ok_or(ModelError::NestingTooDeep)?;
    Ok(Borrowed { borrows: child.borrows, visited_depth })
}

/// Maps a model error during child collection to its derive error, preserving growth failures.
const fn derive_model_error(failure: ModelError) -> DeriveError {
    match failure {
        ModelError::Growth(error) => DeriveError::Growth(error),
        ModelError::Malformed | ModelError::NestingTooDeep => DeriveError::Model(failure),
    }
}

/// Maps an unreadable type to a malformed model.
pub(crate) const fn unreadable(_: ViewError) -> ModelError {
    ModelError::Malformed
}

/// Maps an exhausted depth budget to its model error.
pub(crate) const fn too_deep(_: DepthError) -> ModelError {
    ModelError::NestingTooDeep
}

/// Derives the model of `metadata`. Every string and path segment of the result borrows it.
pub fn derive<'metadata>(metadata: &Metadata<'metadata>) -> Result<Model<'metadata>, DeriveError> {
    let collected = construction::collect(metadata).map_err(DeriveError::Construction)?;
    let type_count = cast::widen_u32_to_usize(metadata.type_count());
    let reachable = reachable(metadata, &collected.operations, type_count)?;
    let mut position: Vec<Option<u32>> =
        growth::with_room(type_count, type_count).map_err(DeriveError::Growth)?;
    position.resize(type_count, None);
    let mut types = Vec::new();
    // reason: both tables hold one entry per type id of the metadata.
    for (index, (slot, &is_reachable)) in position.iter_mut().zip(&reachable).enumerate() {
        if !is_reachable {
            continue;
        }
        let id = TypeId::new(u32::try_from(index).map_err(|_overflow| DeriveError::Malformed)?);
        *slot = Some(u32::try_from(types.len()).map_err(|_overflow| DeriveError::Malformed)?);
        growth::push(&mut types, model_type(metadata, id)?, type_count)
            .map_err(DeriveError::Growth)?;
    }
    let children = child_indices(&types, &position)?;
    paths::classify(&mut types, &position).map_err(DeriveError::Model)?;
    mark_input_reach(&collected.operations, &mut types, &position, &children)?;
    mark_recursion(&mut types, &children)?;
    mark_maximum_sizes(&mut types, &position)?;
    mark_inhabited(&mut types, &position)?;
    let model = Model {
        identity: Identity {
            runtime_name: metadata.spec_name(),
            metadata_hash: metadata.content_hash(),
            spec_version: metadata.spec_version(),
            transaction_version: metadata.transaction_version(),
        },
        operations: collected.operations,
        types,
        position,
        outer_call: collected.outer_call,
    };
    validate(&model)?;
    Ok(model)
}

/// Returns, per type id, whether an operation's parameter or output reaches it.
fn reachable(
    metadata: &Metadata<'_>,
    operations: &[Operation<'_>],
    type_count: usize,
) -> Result<Vec<bool>, DeriveError> {
    let mut reached: Vec<bool> =
        growth::with_room(type_count, type_count).map_err(DeriveError::Growth)?;
    reached.resize(type_count, false);
    let mut pending = Vec::new();
    for operation in operations {
        for parameter in operation.parameters() {
            growth::push(&mut pending, parameter.ty, MAX_PENDING_TYPES)
                .map_err(DeriveError::Growth)?;
        }
        if let Some(output) = operation.output() {
            growth::push(&mut pending, output, MAX_PENDING_TYPES).map_err(DeriveError::Growth)?;
        }
    }
    let mut children = Vec::new();
    // Bound: each type id pushes its children once, when it is first reached.
    while let Some(id) = pending.pop() {
        let slot =
            reached.get_mut(cast::widen_u32_to_usize(id.get())).ok_or(DeriveError::Malformed)?;
        if *slot {
            continue;
        }
        *slot = true;
        children.clear();
        let definition = metadata.resolve_definition(id).map_err(DeriveError::Query)?;
        analysis::definition_children(&definition, &mut children).map_err(derive_model_error)?;
        for &child in &children {
            growth::push(&mut pending, child, MAX_PENDING_TYPES).map_err(DeriveError::Growth)?;
        }
    }
    Ok(reached)
}

/// Returns the model type of `id` before its facts are marked.
fn model_type<'metadata>(
    metadata: &Metadata<'metadata>,
    id: TypeId,
) -> Result<Type<'metadata>, DeriveError> {
    let source = metadata.resolve(id).map_err(DeriveError::Query)?;
    let segments = cast::widen_u32_to_usize(source.path.len());
    let mut path = growth::with_room(segments, segments).map_err(DeriveError::Growth)?;
    for segment in &source.path {
        growth::push(&mut path, segment.map_err(unreadable_path)?, segments)
            .map_err(DeriveError::Growth)?;
    }
    let fixed_size =
        metadata.canonical_fixed_size(id).map_err(|_failure| DeriveError::Malformed)?;
    Ok(Type {
        source,
        path,
        fixed_size,
        max_size: None,
        recursive: false,
        inhabited: false,
        reachable_from_input: false,
        path_ownership: PathOwnership::Owner,
    })
}

/// Returns the model indices of each type's children.
fn child_indices(
    types: &[Type<'_>],
    position: &[Option<u32>],
) -> Result<Vec<Vec<u32>>, DeriveError> {
    let table = Table { types, position };
    let mut result = growth::with_room(types.len(), types.len()).map_err(DeriveError::Growth)?;
    let mut ids = Vec::new();
    for ty in types {
        ids.clear();
        analysis::definition_children(&ty.source.type_def, &mut ids).map_err(derive_model_error)?;
        let mut indices =
            growth::with_room(ids.len(), MAX_CHILDREN).map_err(DeriveError::Growth)?;
        for &id in &ids {
            let index = table.index(id).ok_or(DeriveError::Malformed)?;
            growth::push(&mut indices, index, MAX_CHILDREN).map_err(DeriveError::Growth)?;
        }
        growth::push(&mut result, indices, types.len()).map_err(DeriveError::Growth)?;
    }
    Ok(result)
}

/// Marks every type an operation's parameter reaches.
fn mark_input_reach(
    operations: &[Operation<'_>],
    types: &mut [Type<'_>],
    position: &[Option<u32>],
    children: &[Vec<u32>],
) -> Result<(), DeriveError> {
    let mut pending = Vec::new();
    for operation in operations {
        for parameter in operation.parameters() {
            let table = Table { types, position };
            let index = table.index(parameter.ty).ok_or(DeriveError::Malformed)?;
            growth::push(&mut pending, index, MAX_PENDING_TYPES).map_err(DeriveError::Growth)?;
        }
    }
    // Bound: each type pushes its children once, when it is first marked.
    while let Some(index) = pending.pop() {
        let ty = types.get_mut(cast::widen_u32_to_usize(index)).ok_or(DeriveError::Malformed)?;
        if ty.reachable_from_input {
            continue;
        }
        ty.reachable_from_input = true;
        let edges = children.get(cast::widen_u32_to_usize(index)).ok_or(DeriveError::Malformed)?;
        for &child in edges {
            growth::push(&mut pending, child, MAX_PENDING_TYPES).map_err(DeriveError::Growth)?;
        }
    }
    Ok(())
}

/// Marks every type that reaches itself.
fn mark_recursion(types: &mut [Type<'_>], children: &[Vec<u32>]) -> Result<(), DeriveError> {
    let mut recursive: Vec<bool> =
        growth::with_room(types.len(), types.len()).map_err(DeriveError::Growth)?;
    recursive.resize(types.len(), false);
    let mut work = RecursionWork::with_vertices(types.len()).map_err(derive_model_error)?;
    analysis::mark_recursive(children, &mut recursive, &mut work).map_err(derive_model_error)?;
    // reason: `recursive` holds one flag per type.
    for (ty, flag) in types.iter_mut().zip(recursive) {
        ty.recursive = flag;
    }
    Ok(())
}

/// Marks the largest encoded size of every type.
fn mark_maximum_sizes(types: &mut [Type<'_>], position: &[Option<u32>]) -> Result<(), DeriveError> {
    let mut memo: Vec<Option<MaximumSize>> =
        growth::with_room(position.len(), position.len()).map_err(DeriveError::Growth)?;
    memo.resize(position.len(), None);
    let mut sizes = growth::with_room(types.len(), types.len()).map_err(DeriveError::Growth)?;
    let table = Table { types, position };
    for ty in table.types {
        let maximum = analysis::max_encoded_size(&table, ty.source.type_id, Depth::ROOT, &mut memo)
            .map_err(DeriveError::Maximum)?;
        growth::push(&mut sizes, maximum.size, types.len()).map_err(DeriveError::Growth)?;
    }
    // reason: `sizes` holds one entry per type.
    for (ty, size) in types.iter_mut().zip(sizes) {
        ty.max_size = size;
    }
    Ok(())
}

/// Marks every type that has a value.
fn mark_inhabited(types: &mut [Type<'_>], position: &[Option<u32>]) -> Result<(), DeriveError> {
    let mut inhabited = growth::with_room(types.len(), types.len()).map_err(DeriveError::Growth)?;
    let mut memo = inhabited::Memo::with_types(types.len()).map_err(derive_model_error)?;
    let table = Table { types, position };
    for ty in table.types {
        let value =
            inhabited::has_value_with_memo(&table, ty.source.type_id, Depth::ROOT, &mut memo)
                .map_err(derive_model_error)?;
        growth::push(&mut inhabited, value, types.len()).map_err(DeriveError::Growth)?;
    }
    // reason: `inhabited` holds one entry per type.
    for (ty, value) in types.iter_mut().zip(inhabited) {
        ty.inhabited = value;
    }
    Ok(())
}

/// Rejects a model with no runtime name, operation or type, an operation with an empty name, or
/// an outer call of fixed size.
fn validate(model: &Model<'_>) -> Result<(), DeriveError> {
    if model.identity.runtime_name.is_empty()
        || model.operations.is_empty()
        || model.types.is_empty()
    {
        return Err(DeriveError::Malformed);
    }
    let outer_call = model.type_by_id(model.outer_call).ok_or(DeriveError::Malformed)?;
    if outer_call.fixed_size.is_some() {
        return Err(DeriveError::Malformed);
    }
    if model
        .operations
        .iter()
        .any(|operation| operation.name.namespace.is_empty() || operation.name.operation.is_empty())
    {
        return Err(DeriveError::Malformed);
    }
    Ok(())
}

/// Maps an unreadable path to a malformed metadata.
const fn unreadable_path(_: ViewError) -> DeriveError {
    DeriveError::Malformed
}
