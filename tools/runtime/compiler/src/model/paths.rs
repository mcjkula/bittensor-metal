//! Who owns each scale-info path: the one type of an equal group, or nobody when scale-info
//! reused the path for unequal definitions.

use core::cmp::Ordering;

use bittensor_metadata::depth::Depth;

use crate::growth;
use crate::model::{ModelError, PathOwnership, Type, equality};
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
