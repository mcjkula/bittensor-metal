//! Who owns each scale-info path: the one type of an equal group, or nobody when scale-info
//! reused the path for unequal definitions.

use core::cmp::Ordering;

use metadata::depth::Depth;
use metadata::registry::TypeDef;

use crate::growth::{self, GrowError};
use crate::model::{Model, ModelError, PathOwnership, Type, equality};
use crate::names::{self, Case, DefinitionKind, NameError, RustNameError, TypeName};
use crate::table::Table;

/// Marks the ownership of every type's path.
///
/// Types sharing a path form a group in path then type id order. An empty path is anonymous.
/// In a group whose definitions are all equal, the first type owns the path and the others alias
/// it; a group with an unequal member is anonymous as a whole.
pub fn classify(types: &mut [Type<'_>], position: &[Option<u32>]) -> Result<(), ModelError> {
    let mut order = growth::with_room(types.len(), types.len()).map_err(ModelError::Growth)?;
    order.extend(0..types.len());
    order.sort_unstable_by(|&left, &right| match (types.get(left), types.get(right)) {
        (Some(left), Some(right)) => left
            .path
            .cmp(&right.path)
            .then(left.source.type_id.get().cmp(&right.source.type_id.get())),
        (Some(_) | None, _) => Ordering::Equal,
    });
    let mut ownership = growth::with_room(types.len(), types.len()).map_err(ModelError::Growth)?;
    ownership.resize(types.len(), PathOwnership::Owner);
    for group in order.chunk_by(|&left, &right| same_path(types, left, right)) {
        let [owner, others @ ..] = group else { continue };
        let Some(owner_type) = types.get(*owner) else { return Err(ModelError::Malformed) };
        let table = Table { types, position };
        let marked = if owner_type.path.is_empty() {
            PathOwnership::Anonymous
        } else if others.is_empty() {
            continue;
        } else if all_equal(&table, owner_type, others)? {
            PathOwnership::Alias
        } else {
            PathOwnership::Anonymous
        };
        let members = if matches!(marked, PathOwnership::Alias) { others } else { group };
        for &member in members {
            if let Some(slot) = ownership.get_mut(member) {
                *slot = marked;
            }
        }
    }
    // reason: `ownership` holds one entry per type.
    for (ty, marked) in types.iter_mut().zip(ownership) {
        ty.path_ownership = marked;
    }
    Ok(())
}

/// One path-owning model type with its filtered scale-info path and derived Rust name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnedRustName<'metadata> {
    /// Index of the path owner in [`Model::types`].
    pub index: usize,
    /// Filtered scale-info path segments (banned module segments removed), ending in the type leaf.
    pub path: Vec<&'metadata [u8]>,
    /// Derived Rust type name.
    pub name: String,
}

/// Reasons derived Rust type names for a model could not be computed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RustNamesError {
    /// A collection did not grow; the inner error says why.
    Growth(GrowError),
    /// A path-owning type had an empty path.
    Malformed,
    /// A module segment could not be spelled.
    Name(NameError),
    /// Rust type naming failed.
    RustName(RustNameError),
}

/// Derives the Rust type name and filtered scale-info path of every path-owning type in `model`.
pub(crate) fn derive_rust_names<'metadata>(
    model: &Model<'metadata>,
    limit: usize,
) -> Result<Vec<OwnedRustName<'metadata>>, RustNamesError> {
    let mut owners = Vec::new();
    let mut paths: Vec<Vec<&'metadata [u8]>> = Vec::new();
    for (index, ty) in model.types.iter().enumerate() {
        if !ty.has_path() {
            continue;
        }
        let (leaf, modules) = ty.path.split_last().ok_or(RustNamesError::Malformed)?;
        let mut path = Vec::new();
        for &segment in modules {
            let snake = names::identifier(segment, Case::Snake).map_err(RustNamesError::Name)?;
            if !names::is_banned_module(&snake) {
                growth::push(&mut path, segment, limit).map_err(RustNamesError::Growth)?;
            }
        }
        growth::push(&mut path, *leaf, limit).map_err(RustNamesError::Growth)?;
        let kind = definition_kind(&ty.source.type_def);
        growth::push(&mut owners, (index, kind), limit).map_err(RustNamesError::Growth)?;
        growth::push(&mut paths, path, limit).map_err(RustNamesError::Growth)?;
    }
    let mut requests = Vec::new();
    // reason: one path per owner, pushed together above.
    for (&(_, kind), path) in owners.iter().zip(&paths) {
        growth::push(&mut requests, TypeName { path, kind }, limit)
            .map_err(RustNamesError::Growth)?;
    }
    let spelled = names::rust_types(&requests).map_err(RustNamesError::RustName)?;
    let mut output = growth::with_room(owners.len(), limit).map_err(RustNamesError::Growth)?;
    // reason: `rust_types` returns one name per request, in order.
    for (((index, _), path), name) in owners.into_iter().zip(paths).zip(spelled) {
        growth::push(&mut output, OwnedRustName { index, path, name }, limit)
            .map_err(RustNamesError::Growth)?;
    }
    Ok(output)
}

/// Returns the definition kind that selects the fallback noun of a banned trailing word.
const fn definition_kind(definition: &TypeDef<'_>) -> DefinitionKind {
    match definition {
        TypeDef::Composite(_) => DefinitionKind::Composite,
        TypeDef::Variant(_) => DefinitionKind::Variant,
        TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => DefinitionKind::Plain,
    }
}

/// Returns whether the types at `left` and `right` have the same path.
fn same_path(types: &[Type<'_>], left: usize, right: usize) -> bool {
    match (types.get(left), types.get(right)) {
        (Some(left), Some(right)) => left.path == right.path,
        (Some(_) | None, _) => false,
    }
}

/// Returns whether every type at `others` has a definition equal to `owner`'s.
fn all_equal(
    table: &Table<'_, '_>,
    owner: &Type<'_>,
    others: &[usize],
) -> Result<bool, ModelError> {
    for &candidate in others {
        let Some(candidate) = table.types.get(candidate) else { return Err(ModelError::Malformed) };
        if !equality::equal_definitions(table, owner, candidate, Depth::ROOT)? {
            return Ok(false);
        }
    }
    Ok(true)
}
