//! The synthetic types of a verified proof: the primitives, the compacts, the unit and the bit
//! orders a proof names by tag, numbered from one past every type id the proof names.

use crate::cast;
use crate::decode::QueryError;
use crate::proof::wire::{self, Proof, ProofTypeDef};
use crate::proof::{self, ProofError};
use crate::registry::bits::{BitOrder, BitSequenceDef};
use crate::registry::field::Fields;
use crate::registry::path::Path;
use crate::registry::reference::{self, TypeRef};
use crate::registry::wire::ViewError;
use crate::registry::{PortableType, Primitive, TypeDef, TypeForm, TypeId, TypeIds};

/// Path segments of a compact: `Compact` and the primitive's name.
const COMPACT_SEGMENTS: u32 = 2;

/// Path segments of a bit order: `bitvec`, `order` and the order's name.
const ORDER_SEGMENTS: u32 = 3;

/// The path of each synthetic primitive, by wire index: one segment, its name.
const PRIMITIVE_PATHS: [&[u8]; 15] = [
    &[16, b'b', b'o', b'o', b'l'],
    &[16, b'c', b'h', b'a', b'r'],
    &[12, b's', b't', b'r'],
    &[8, b'u', b'8'],
    &[12, b'u', b'1', b'6'],
    &[12, b'u', b'3', b'2'],
    &[12, b'u', b'6', b'4'],
    &[16, b'u', b'1', b'2', b'8'],
    &[16, b'u', b'2', b'5', b'6'],
    &[8, b'i', b'8'],
    &[12, b'i', b'1', b'6'],
    &[12, b'i', b'3', b'2'],
    &[12, b'i', b'6', b'4'],
    &[16, b'i', b'1', b'2', b'8'],
    &[16, b'i', b'2', b'5', b'6'],
];

/// The path of each synthetic compact, from `u8` to `u256`: `Compact` and the primitive's name.
const COMPACT_PATHS: [&[u8]; 6] = [
    &[28, b'C', b'o', b'm', b'p', b'a', b'c', b't', 8, b'u', b'8'],
    &[28, b'C', b'o', b'm', b'p', b'a', b'c', b't', 12, b'u', b'1', b'6'],
    &[28, b'C', b'o', b'm', b'p', b'a', b'c', b't', 12, b'u', b'3', b'2'],
    &[28, b'C', b'o', b'm', b'p', b'a', b'c', b't', 12, b'u', b'6', b'4'],
    &[28, b'C', b'o', b'm', b'p', b'a', b'c', b't', 16, b'u', b'1', b'2', b'8'],
    &[28, b'C', b'o', b'm', b'p', b'a', b'c', b't', 16, b'u', b'2', b'5', b'6'],
];

/// The path of bitvec's `Lsb0` order.
const LSB0_PATH: &[u8] = &[
    24, b'b', b'i', b't', b'v', b'e', b'c', 20, b'o', b'r', b'd', b'e', b'r', 16, b'L', b's', b'b',
    b'0',
];

/// The path of bitvec's `Msb0` order.
const MSB0_PATH: &[u8] = &[
    24, b'b', b'i', b't', b'v', b'e', b'c', 20, b'o', b'r', b'd', b'e', b'r', 16, b'M', b's', b'b',
    b'0',
];

/// Returns the first synthetic type id given the maximum type id already seen among the leaves.
pub(crate) fn base_from_extrinsic(
    proof: &Proof<'_>,
    mut maximum: Option<u32>,
) -> Result<u32, ProofError> {
    let extrinsic = &proof.extrinsic;
    for ty in [extrinsic.address_ty, extrinsic.call_ty, extrinsic.signature_ty] {
        type_ref_maximum(ty, &mut maximum);
    }
    for extension in &extrinsic.signed_extensions() {
        let extension = extension.map_err(proof::malformed)?;
        type_ref_maximum(extension.included_in_extrinsic, &mut maximum);
        type_ref_maximum(extension.included_in_signed_data, &mut maximum);
    }
    let start = match maximum {
        Some(value) => value.checked_add(1).ok_or(ProofError::ProofMalformed)?,
        None => 0,
    };
    let last = reference::SYNTHETIC_TYPES.checked_sub(1).ok_or(ProofError::ProofMalformed)?;
    let _: u32 = start.checked_add(last).ok_or(ProofError::ProofMalformed)?;
    Ok(start)
}

/// Raises `maximum` to every type id a definition references.
pub(crate) fn type_def_maximum(
    definition: &ProofTypeDef<'_>,
    maximum: &mut Option<u32>,
) -> Result<(), ProofError> {
    match *definition {
        ProofTypeDef::Composite(fields)
        | ProofTypeDef::Enumeration(wire::Enumeration { name: _, fields, index: _ }) => {
            for field in &fields {
                type_ref_maximum(field.map_err(proof::malformed)?.ty, maximum);
            }
        }
        ProofTypeDef::Sequence(ty) | ProofTypeDef::Array { len: _, ty } => {
            type_ref_maximum(ty, maximum);
        }
        ProofTypeDef::Tuple(items) => {
            for item in &items {
                type_ref_maximum(item.map_err(proof::malformed)?, maximum);
            }
        }
        ProofTypeDef::BitSequence { num_bytes: _, order: _ } => {}
    }
    Ok(())
}

/// Raises `maximum` to the type id a reference names, if it names one of the proof.
fn type_ref_maximum(ty: TypeRef, maximum: &mut Option<u32>) {
    if let TypeRef::PerId(id) = ty {
        include(maximum, id);
    }
}

/// Raises `maximum` to `value`.
pub(crate) fn include(maximum: &mut Option<u32>, value: u32) {
    *maximum = Some(match *maximum {
        Some(current) => current.max(value),
        None => value,
    });
}

/// Returns the store primitive of a bit sequence whose store is `num_bytes` wide.
pub(crate) const fn store_primitive(num_bytes: u8) -> Option<Primitive> {
    match num_bytes {
        1 => Some(Primitive::U8),
        2 => Some(Primitive::U16),
        4 => Some(Primitive::U32),
        8 => Some(Primitive::U64),
        _ => None,
    }
}

/// Returns the definition of synthetic type `id` without looking up its path segments.
pub(crate) fn type_def<'bytes>(
    id: TypeId,
    synthetic_start: u32,
) -> Result<TypeDef<'bytes>, QueryError> {
    let offset = id.get().checked_sub(synthetic_start).ok_or(QueryError::UnknownType)?;
    let form = TypeForm::Proof(synthetic_start);
    let unit_fields = Fields::from_parts(0, &[], form);
    match offset {
        reference::VOID_OFFSET => Ok(TypeDef::Tuple(TypeIds::from_parts(0, &[], form))),
        reference::LSB0_OFFSET | reference::MSB0_OFFSET => Ok(TypeDef::Composite(unit_fields)),
        _ => {
            let Ok(index) = u8::try_from(offset) else { return Err(QueryError::UnknownType) };
            if let Some(primitive) = Primitive::try_from_index(index) {
                return Ok(TypeDef::Primitive(primitive));
            }
            let inner =
                offset.checked_sub(reference::COMPACT_OFFSET).ok_or(QueryError::UnknownType)?;
            let compact = inner
                .checked_sub(cast::widen_u8_to_u32(Primitive::U8.code()))
                .ok_or(QueryError::UnknownType)?;
            if cast::widen_u32_to_usize(compact) >= COMPACT_PATHS.len() {
                return Err(QueryError::UnknownType);
            }
            let Ok(inner) = reference::synthetic(synthetic_start, inner) else {
                return Err(QueryError::Malformed);
            };
            Ok(TypeDef::Compact(inner))
        }
    }
}

/// Returns the synthetic type `id`: a primitive, a compact, the unit or a bit order.
pub(crate) fn portable<'bytes>(
    id: TypeId,
    synthetic_start: u32,
) -> Result<PortableType<'bytes>, QueryError> {
    let offset = id.get().checked_sub(synthetic_start).ok_or(QueryError::UnknownType)?;
    let form = TypeForm::Proof(synthetic_start);
    let unit_fields = Fields::from_parts(0, &[], form);
    let (path, type_def) = match offset {
        reference::VOID_OFFSET => {
            (Path::from_parts(0, &[], ()), TypeDef::Tuple(TypeIds::from_parts(0, &[], form)))
        }
        reference::LSB0_OFFSET => {
            (Path::from_parts(ORDER_SEGMENTS, LSB0_PATH, ()), TypeDef::Composite(unit_fields))
        }
        reference::MSB0_OFFSET => {
            (Path::from_parts(ORDER_SEGMENTS, MSB0_PATH, ()), TypeDef::Composite(unit_fields))
        }
        _ => scalar(offset, synthetic_start)?,
    };
    Ok(PortableType { type_id: id, path, type_def })
}

/// Returns the path and definition of the synthetic primitive or compact at `offset`.
fn scalar<'bytes>(
    offset: u32,
    synthetic_start: u32,
) -> Result<(Path<'bytes>, TypeDef<'bytes>), QueryError> {
    let Ok(index) = u8::try_from(offset) else { return Err(QueryError::UnknownType) };
    if let Some(primitive) = Primitive::try_from_index(index) {
        let &path = PRIMITIVE_PATHS.get(usize::from(index)).ok_or(QueryError::UnknownType)?;
        return Ok((Path::from_parts(1, path, ()), TypeDef::Primitive(primitive)));
    }
    let inner = offset.checked_sub(reference::COMPACT_OFFSET).ok_or(QueryError::UnknownType)?;
    let compact = inner.checked_sub(cast::widen_u8_to_u32(Primitive::U8.code()));
    let compact = compact.ok_or(QueryError::UnknownType)?;
    let &path =
        COMPACT_PATHS.get(cast::widen_u32_to_usize(compact)).ok_or(QueryError::UnknownType)?;
    let Ok(inner) = reference::synthetic(synthetic_start, inner) else {
        return Err(QueryError::Malformed);
    };
    Ok((Path::from_parts(COMPACT_SEGMENTS, path, ()), TypeDef::Compact(inner)))
}

/// Returns the store and order types of a proof bit sequence.
pub(crate) fn bit_sequence_def(
    num_bytes: u8,
    order: BitOrder,
    synthetic_start: u32,
) -> Result<BitSequenceDef, QueryError> {
    let store = store_primitive(num_bytes).ok_or(QueryError::Malformed)?;
    let order_offset = match order {
        BitOrder::Lsb0 => reference::LSB0_OFFSET,
        BitOrder::Msb0 => reference::MSB0_OFFSET,
    };
    let store_offset = cast::widen_u8_to_u32(store.code());
    let store_type = reference::synthetic(synthetic_start, store_offset);
    let order_type = reference::synthetic(synthetic_start, order_offset);
    Ok(BitSequenceDef {
        store_type: store_type.map_err(query_malformed)?,
        order_type: order_type.map_err(query_malformed)?,
    })
}

/// Maps an unreadable leaf to a malformed lookup.
pub(crate) const fn query_malformed(_: ViewError) -> QueryError {
    QueryError::Malformed
}
