//! Structural equality of two type definitions, which decides whether types that share a
//! scale-info path may share one generated declaration.

use metadata::depth::Depth;
use metadata::registry::field::Fields;
use metadata::registry::variant::Variants;
use metadata::registry::{TypeDef, TypeId, TypeIds};

use crate::model::{self, ModelError, Type};
use crate::table::Table;

/// A pair of types the comparison is inside, and the pairs around it.
#[derive(Debug, Clone, Copy)]
struct Pair<'outer> {
    /// The left type.
    left: TypeId,
    /// The right type.
    right: TypeId,
    /// The pair this one is inside.
    previous: Option<&'outer Self>,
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
    fn variants(&self, left: &Variants<'_>, right: &Variants<'_>) -> Result<bool, ModelError> {
        if left.len() != right.len() {
            return Ok(false);
        }
        let mut peers = right.iter();
        for variant in left.iter() {
            let variant = variant.map_err(model::unreadable)?;
            let Some(peer) = peers.next() else { return Ok(false) };
            let peer = peer.map_err(model::unreadable)?;
            if variant.index != peer.index
                || variant.name != peer.name
                || !self.fields(&variant.fields, &peer.fields)?
            {
                return Ok(false);
            }
        }
        Ok(peers.next().is_none())
    }

    /// Compares two field lists: same length, and per position the same name and an equal type.
    fn fields(&self, left: &Fields<'_>, right: &Fields<'_>) -> Result<bool, ModelError> {
        if left.len() != right.len() {
            return Ok(false);
        }
        let mut peers = right.iter();
        for field in left {
            let field = field.map_err(model::unreadable)?;
            let Some(peer) = peers.next() else { return Ok(false) };
            let peer = peer.map_err(model::unreadable)?;
            if field.name != peer.name || !self.ids(field.ty, peer.ty)? {
                return Ok(false);
            }
        }
        Ok(peers.next().is_none())
    }

    /// Compares two tuples: same length, and per position an equal type.
    fn items(&self, left: &TypeIds<'_>, right: &TypeIds<'_>) -> Result<bool, ModelError> {
        if left.len() != right.len() {
            return Ok(false);
        }
        let mut peers = right.iter();
        for item in left {
            let item = item.map_err(model::unreadable)?;
            let Some(peer) = peers.next() else { return Ok(false) };
            if !self.ids(item, peer.map_err(model::unreadable)?)? {
                return Ok(false);
            }
        }
        Ok(peers.next().is_none())
    }

    /// Compares two child types, one level down.
    fn ids(&self, left: TypeId, right: TypeId) -> Result<bool, ModelError> {
        let left_type = self.types.get(left).ok_or(ModelError::Malformed)?;
        let right_type = self.types.get(right).ok_or(ModelError::Malformed)?;
        let mut previous = Some(self.ancestors);
        // Bound: one pair per nesting level, at most the metadata's depth budget.
        while let Some(pair) = previous {
            if pair.left == left && pair.right == right {
                return Ok(true);
            }
            previous = pair.previous;
        }
        let depth = self.depth.descend().map_err(model::too_deep)?;
        equal_at(self.types, left_type, right_type, depth, Some(self.ancestors))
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
    equal_at(types, left, right, depth, None)
}

/// Compares two definitions inside the pairs `ancestors`.
fn equal_at(
    types: &Table<'_, '_>,
    left: &Type<'_>,
    right: &Type<'_>,
    depth: Depth,
    ancestors: Option<&Pair<'_>>,
) -> Result<bool, ModelError> {
    if left.fixed_size != right.fixed_size {
        return Ok(false);
    }
    let pair = Pair { left: left.source.type_id, right: right.source.type_id, previous: ancestors };
    let walk = Walk { types, depth, ancestors: &pair };
    match (left.source.type_def, right.source.type_def) {
        (TypeDef::Primitive(value), TypeDef::Primitive(other)) => Ok(value == other),
        (TypeDef::Array { len, ty }, TypeDef::Array { len: other_len, ty: other_ty }) => {
            Ok(len == other_len && walk.ids(ty, other_ty)?)
        }
        (TypeDef::Composite(value), TypeDef::Composite(other)) => walk.fields(&value, &other),
        (TypeDef::Tuple(value), TypeDef::Tuple(other)) => walk.items(&value, &other),
        (TypeDef::Sequence(value), TypeDef::Sequence(other))
        | (TypeDef::Compact(value), TypeDef::Compact(other)) => walk.ids(value, other),
        (TypeDef::BitSequence(value), TypeDef::BitSequence(other)) => Ok(walk
            .ids(value.store_type, other.store_type)?
            && walk.ids(value.order_type, other.order_type)?),
        (TypeDef::Variant(value), TypeDef::Variant(other)) => walk.variants(&value, &other),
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
        ) => Ok(false),
    }
}
