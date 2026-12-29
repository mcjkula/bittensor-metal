//! RFC-0078 type references: a primitive, a compact primitive, the unit or a type of the proof.
//!
//! A proof names the primitives, the compacts and the unit by tag instead of by type id. A
//! verified proof gives each of them a synthetic type id, counted from the first id after the
//! proof's own types.

use crate::registry::TypeId;
use crate::registry::wire::{self, ViewError};

/// Tag of the first compact reference.
const COMPACT_FIRST: u8 = 15;

/// Tag of the last compact reference.
const COMPACT_LAST: u8 = 20;

/// What the tag of a compact reference exceeds the wire index of its primitive by.
const COMPACT_TAG_SHIFT: u8 = 12;

/// Tag of the unit reference.
const VOID: u8 = 21;

/// Tag of a reference to a type of the proof.
const PER_ID: u8 = 22;

/// Synthetic offset of the first compact: a compact `u8` follows the 15 primitives.
pub(crate) const COMPACT_OFFSET: u32 = 12;

/// Synthetic offset of the unit.
pub(crate) const VOID_OFFSET: u32 = 21;

/// Synthetic offset of the `Lsb0` bit order.
pub(crate) const LSB0_OFFSET: u32 = 22;

/// Synthetic offset of the `Msb0` bit order.
pub(crate) const MSB0_OFFSET: u32 = 23;

/// Number of synthetic types.
pub(crate) const SYNTHETIC_TYPES: u32 = 24;

/// A type reference of an RFC-0078 proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TypeRef {
    /// The primitive with this wire index.
    Primitive(u8),
    /// A compact of the primitive with this wire index.
    Compact(u8),
    /// The unit.
    Void,
    /// The type of the proof with this id.
    PerId(u32),
}

impl TypeRef {
    /// Reconstructs the type reference whose resolved id in a proof starting synthetic ids at
    /// `synthetic_start` is `id`.
    pub(crate) fn try_from_type_id(id: TypeId, synthetic_start: u32) -> Result<Self, ViewError> {
        let Some(offset) = id.get().checked_sub(synthetic_start) else {
            return Ok(Self::PerId(id.get()));
        };
        let Ok(tag) = u8::try_from(offset) else { return Err(ViewError::Malformed) };
        match tag {
            0..COMPACT_FIRST => Ok(Self::Primitive(tag)),
            COMPACT_FIRST..=COMPACT_LAST => {
                Ok(Self::Compact(tag.saturating_sub(COMPACT_TAG_SHIFT)))
            }
            VOID => Ok(Self::Void),
            _ => Err(ViewError::Malformed),
        }
    }

    /// Returns the type id the reference names in a proof whose synthetic types start at
    /// `synthetic_start`.
    pub fn type_id(self, synthetic_start: u32) -> Result<TypeId, ViewError> {
        let offset = match self {
            Self::Primitive(index) => u32::from(index),
            Self::Compact(index) => {
                COMPACT_OFFSET.checked_add(u32::from(index)).ok_or(ViewError::Malformed)?
            }
            Self::Void => VOID_OFFSET,
            Self::PerId(id) => return Ok(TypeId::new(id)),
        };
        synthetic(synthetic_start, offset)
    }
}

/// Returns the synthetic type at `offset` from `synthetic_start`.
pub(crate) fn synthetic(synthetic_start: u32, offset: u32) -> Result<TypeId, ViewError> {
    let id = synthetic_start.checked_add(offset).ok_or(ViewError::Malformed)?;
    Ok(TypeId::new(id))
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes a type reference.
pub fn decode(input: &[u8]) -> Result<(TypeRef, &[u8]), ViewError> {
    let (tag, rest) = wire::byte(input)?;
    let reference = match tag {
        0..COMPACT_FIRST => TypeRef::Primitive(tag),
        COMPACT_FIRST..=COMPACT_LAST => {
            TypeRef::Compact(tag.checked_sub(COMPACT_TAG_SHIFT).ok_or(ViewError::Malformed)?)
        }
        VOID => TypeRef::Void,
        PER_ID => {
            let (id, after) = wire::compact_u32(rest)?;
            return Ok((TypeRef::PerId(id), after));
        }
        _ => return Err(ViewError::Malformed),
    };
    Ok((reference, rest))
}

/// Decodes a type reference directly into its resolved type id without staging [`TypeRef`] or
/// calling out of line.
#[inline]
pub(crate) fn decode_type_id(
    input: &[u8],
    synthetic_start: u32,
) -> Result<(TypeId, &[u8]), ViewError> {
    let (tag, rest) = wire::byte(input)?;
    if tag == PER_ID {
        let (id, after) = wire::compact_u32(rest)?;
        return Ok((TypeId::new(id), after));
    }
    if tag > VOID {
        return Err(ViewError::Malformed);
    }
    let id = synthetic(synthetic_start, u32::from(tag))?;
    Ok((id, rest))
}

/// Decodes a type reference as the type id it names in a proof whose synthetic types start at
/// `synthetic_start`.
pub(crate) fn type_id(input: &[u8], synthetic_start: u32) -> Result<(TypeId, &[u8]), ViewError> {
    let (reference, rest) = decode(input)?;
    Ok((reference.type_id(synthetic_start)?, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_type_references_accept_char() {
        assert_eq!(decode(&[1]), Ok((TypeRef::Primitive(1), &[][..])));
    }

    #[test]
    fn every_tag_names_its_reference_and_the_next_is_rejected() {
        assert_eq!(decode(&[14]), Ok((TypeRef::Primitive(14), &[][..])));
        assert_eq!(decode(&[15]), Ok((TypeRef::Compact(3), &[][..])));
        assert_eq!(decode(&[20]), Ok((TypeRef::Compact(8), &[][..])));
        assert_eq!(decode(&[21]), Ok((TypeRef::Void, &[][..])));
        assert_eq!(decode(&[22, 8]), Ok((TypeRef::PerId(2), &[][..])));
        assert_eq!(decode(&[22]), Err(ViewError::Malformed));
        assert_eq!(decode(&[23]), Err(ViewError::Malformed));
        assert_eq!(decode(&[]), Err(ViewError::Malformed));
    }

    #[test]
    fn synthetic_ids_count_from_the_start_and_reject_overflow() {
        assert_eq!(TypeRef::Compact(3).type_id(100), Ok(TypeId::new(115)));
        assert_eq!(TypeRef::Void.type_id(100), Ok(TypeId::new(121)));
        assert_eq!(TypeRef::PerId(u32::MAX).type_id(100), Ok(TypeId::new(u32::MAX)));
        assert_eq!(TypeRef::Void.type_id(u32::MAX - 21), Ok(TypeId::new(u32::MAX)));
        assert_eq!(TypeRef::Void.type_id(u32::MAX - 20), Err(ViewError::Malformed));
    }

    #[test]
    fn type_ref_round_trips_through_resolved_type_ids() {
        let start = 100_u32;
        for primitive in 0..COMPACT_FIRST {
            let reference = TypeRef::Primitive(primitive);
            let id = reference.type_id(start).unwrap();
            assert_eq!(TypeRef::try_from_type_id(id, start), Ok(reference));
        }
        for compact in 3..=8_u8 {
            let reference = TypeRef::Compact(compact);
            let id = reference.type_id(start).unwrap();
            assert_eq!(TypeRef::try_from_type_id(id, start), Ok(reference));
        }
        let void_id = TypeRef::Void.type_id(start).unwrap();
        assert_eq!(TypeRef::try_from_type_id(void_id, start), Ok(TypeRef::Void));
        assert_eq!(TypeRef::try_from_type_id(TypeId::new(42), start), Ok(TypeRef::PerId(42)));
        assert_eq!(
            TypeRef::try_from_type_id(TypeId::new(start + 22), start),
            Err(ViewError::Malformed)
        );
    }
}
