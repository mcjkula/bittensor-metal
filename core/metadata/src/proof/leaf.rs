//! The bytes RFC-0078 hashes: a lookup leaf per type or enum variant an extrinsic reaches, and
//! the extrinsic metadata.

use bittensor_scale::compact;

use crate::decode::open::Metadata;
use crate::depth::Depth;
use crate::proof::{GenerateError, wire};
use crate::query;
use crate::registry::bits::{BitOrder, BitSequenceDef};
use crate::registry::field::Fields;
use crate::registry::path::Path;
use crate::registry::variant::Variant;
use crate::registry::{Primitive, TypeId, TypeIds, TypeKind};

/// Extrinsic version the metadata digest covers.
const EXTRINSIC_VERSION: u8 = 4;

/// Reference tag of a compact `u8`; the wider unsigned compacts follow it.
const COMPACT_U8: u8 = 15;

/// Reference tag of a compact `u16`.
const COMPACT_U16: u8 = 16;

/// Reference tag of a compact `u32`.
const COMPACT_U32: u8 = 17;

/// Reference tag of a compact `u64`.
const COMPACT_U64: u8 = 18;

/// Reference tag of a compact `u128`.
const COMPACT_U128: u8 = 19;

/// Reference tag of a compact `u256`.
const COMPACT_U256: u8 = 20;

/// Tag of an absent option.
const NONE: u8 = 0;

/// Tag of a present option.
const SOME: u8 = 1;

/// Reference tag of the unit.
const VOID: u8 = 21;

/// Reference tag of a type of the proof.
const PER_ID: u8 = 22;

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// Writes bytes into an output, or only counts them.
#[derive(Debug)]
pub(crate) struct Sink<'output> {
    /// The output, or `None` to count.
    output: Option<&'output mut [u8]>,
    /// Bytes written or counted.
    written: usize,
}

impl<'output> Sink<'output> {
    /// A sink that only counts.
    pub(crate) const fn counting() -> Self {
        Self { output: None, written: 0 }
    }

    /// A sink that writes into `output`.
    pub(crate) const fn into(output: &'output mut [u8]) -> Self {
        Self { output: Some(output), written: 0 }
    }

    /// Returns the bytes written or counted.
    pub(crate) const fn written(&self) -> usize {
        self.written
    }

    /// Appends `bytes`.
    pub(crate) fn bytes(&mut self, bytes: &[u8]) -> Result<(), GenerateError> {
        let end = self.written.checked_add(bytes.len()).ok_or(GenerateError::Overflow)?;
        if let Some(output) = self.output.as_deref_mut() {
            let slots = output.get_mut(self.written..end).ok_or(GenerateError::Malformed)?;
            // reason: the slots were cut to the length of `bytes`.
            for (slot, &byte) in slots.iter_mut().zip(bytes) {
                *slot = byte;
            }
        }
        self.written = end;
        Ok(())
    }

    /// Appends one byte.
    pub(crate) fn byte(&mut self, byte: u8) -> Result<(), GenerateError> {
        self.bytes(&[byte])
    }

    /// Appends a compact integer.
    pub(crate) fn compact(&mut self, value: u128) -> Result<(), GenerateError> {
        let mut encoded = [0_u8; compact::MAX_ENCODED_BYTES];
        let Ok(len) = compact::encode_into(value, &mut encoded) else {
            return Err(GenerateError::Malformed);
        };
        self.bytes(encoded.get(..len).ok_or(GenerateError::Malformed)?)
    }

    /// Appends a compact length and `bytes`.
    pub(crate) fn text(&mut self, bytes: &[u8]) -> Result<(), GenerateError> {
        let Ok(len) = u32::try_from(bytes.len()) else { return Err(GenerateError::Overflow) };
        self.compact(u128::from(len))?;
        self.bytes(bytes)
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// What one leaf holds: a type, or one variant of an enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeafDef<'bytes> {
    /// A composite.
    Composite(Fields<'bytes>),
    /// One variant of an enum.
    Enumeration(Variant<'bytes>),
    /// A sequence.
    Sequence(TypeId),
    /// An array.
    Array {
        /// Number of elements.
        len: u32,
        /// Element type.
        ty: TypeId,
    },
    /// A tuple.
    Tuple(TypeIds<'bytes>),
    /// A bit sequence.
    BitSequence(BitSequenceDef),
}

/// Writes the extrinsic metadata RFC-0078 hashes.
pub(crate) fn encode_extrinsic_metadata(
    metadata: &Metadata<'_>,
    sink: &mut Sink<'_>,
) -> Result<(), GenerateError> {
    let extrinsic = metadata.extrinsic().map_err(GenerateError::query)?;
    let header = extrinsic.header;
    if !header.supported_versions.contains(&EXTRINSIC_VERSION) {
        return Err(GenerateError::UnsupportedExtrinsicVersion);
    }
    let count = metadata.extension_count().ok_or(GenerateError::UnsupportedExtrinsicVersion)?;
    sink.byte(EXTRINSIC_VERSION)?;
    encode_type_ref(metadata, header.address_ty, sink)?;
    encode_type_ref(metadata, header.call_ty, sink)?;
    encode_type_ref(metadata, header.signature_ty, sink)?;
    sink.compact(u128::from(count))?;
    let mut extensions =
        metadata.transaction_extension_cursor().map_err(GenerateError::extensions)?;
    // Bound: visits each transaction extension in the metadata once.
    while let Some(extension) = extensions.next(metadata).map_err(GenerateError::view)? {
        sink.text(extension.identifier)?;
        encode_type_ref(metadata, extension.ty, sink)?;
        encode_type_ref(metadata, extension.implicit, sink)?;
    }
    Ok(())
}

/// Writes one lookup leaf: the type's path, its definition and its rank among the types an
/// extrinsic reaches.
pub(crate) fn write_lookup(
    metadata: &Metadata<'_>,
    path: &Path<'_>,
    dense_id: u32,
    type_def: &LeafDef<'_>,
    sink: &mut Sink<'_>,
) -> Result<(), GenerateError> {
    sink.compact(u128::from(path.len()))?;
    for segment in path {
        sink.text(segment.map_err(GenerateError::view)?)?;
    }
    encode_type_def(metadata, type_def, sink)?;
    sink.compact(u128::from(dense_id))
}

/// Writes a leaf definition.
fn encode_type_def(
    metadata: &Metadata<'_>,
    type_def: &LeafDef<'_>,
    sink: &mut Sink<'_>,
) -> Result<(), GenerateError> {
    match *type_def {
        LeafDef::Composite(fields) => {
            sink.byte(wire::COMPOSITE)?;
            encode_fields(metadata, &fields, sink)
        }
        LeafDef::Enumeration(variant) => {
            sink.byte(wire::ENUMERATION)?;
            sink.text(variant.name)?;
            encode_fields(metadata, &variant.fields, sink)?;
            sink.compact(u128::from(variant.index))
        }
        LeafDef::Sequence(item) => {
            sink.byte(wire::SEQUENCE)?;
            encode_type_ref(metadata, item, sink)
        }
        LeafDef::Array { len, ty } => {
            sink.byte(wire::ARRAY)?;
            sink.bytes(&len.to_le_bytes())?;
            encode_type_ref(metadata, ty, sink)
        }
        LeafDef::Tuple(items) => {
            sink.byte(wire::TUPLE)?;
            sink.compact(u128::from(items.len()))?;
            for item in &items {
                encode_type_ref(metadata, item.map_err(GenerateError::view)?, sink)?;
            }
            Ok(())
        }
        LeafDef::BitSequence(definition) => {
            let format =
                query::bit_sequence_format(metadata, definition).map_err(GenerateError::query)?;
            let Ok(store_bytes) = u8::try_from(format.store.byte_len()) else {
                return Err(GenerateError::Overflow);
            };
            encode_bit_sequence(store_bytes, format.order, sink)
        }
    }
}

/// Writes a bit-sequence definition: its store width and whether the order is `Lsb0`.
pub(crate) fn encode_bit_sequence(
    store_bytes: u8,
    order: BitOrder,
    sink: &mut Sink<'_>,
) -> Result<(), GenerateError> {
    sink.byte(wire::BIT_SEQUENCE)?;
    sink.byte(store_bytes)?;
    sink.byte(match order {
        BitOrder::Lsb0 => wire::LSB0,
        BitOrder::Msb0 => wire::MSB0,
    })
}

/// Writes fields: each optional name, type reference and optional type name.
fn encode_fields(
    metadata: &Metadata<'_>,
    fields: &Fields<'_>,
    sink: &mut Sink<'_>,
) -> Result<(), GenerateError> {
    sink.compact(u128::from(fields.len()))?;
    for field in fields {
        let field = field.map_err(GenerateError::view)?;
        encode_optional(field.name, sink)?;
        encode_type_ref(metadata, field.ty, sink)?;
        encode_optional(field.type_name, sink)?;
    }
    Ok(())
}

/// Writes an optional string.
fn encode_optional(value: Option<&[u8]>, sink: &mut Sink<'_>) -> Result<(), GenerateError> {
    match value {
        Some(bytes) => {
            sink.byte(SOME)?;
            sink.text(bytes)
        }
        None => sink.byte(NONE),
    }
}

/// Writes the reference to `id`: a primitive or compact by tag, a type an extrinsic reaches by
/// its rank, and any other type as the unit.
fn encode_type_ref(
    metadata: &Metadata<'_>,
    id: TypeId,
    sink: &mut Sink<'_>,
) -> Result<(), GenerateError> {
    let summary = metadata.view().summary_of(id).map_err(GenerateError::query)?;
    match summary.kind {
        TypeKind::Primitive => {
            let Ok(code) = u8::try_from(summary.data0) else {
                return Err(GenerateError::Malformed);
            };
            if Primitive::try_from_index(code).is_none() {
                return Err(GenerateError::Malformed);
            }
            sink.byte(code)
        }
        TypeKind::Compact => {
            let inner = TypeId::new(summary.data0);
            if !metadata.has_type(inner) {
                return Err(GenerateError::Malformed);
            }
            let below = Depth::ROOT.descend().map_err(GenerateError::depth)?;
            let resolved = query::resolve_primitive(metadata, inner, below)
                .map_err(GenerateError::primitive)?;
            let tag = match resolved.primitive {
                Some(primitive) => compact_tag(primitive)?,
                None => VOID,
            };
            sink.byte(tag)
        }
        TypeKind::Composite
        | TypeKind::Variant
        | TypeKind::Sequence
        | TypeKind::Array
        | TypeKind::Tuple
        | TypeKind::BitSequence => {
            match metadata.extrinsic_type_dense(id).map_err(GenerateError::query)? {
                Some(dense) => {
                    sink.byte(PER_ID)?;
                    sink.compact(u128::from(dense))
                }
                None => sink.byte(VOID),
            }
        }
    }
}

/// Returns the reference tag of a compact of `primitive`.
const fn compact_tag(primitive: Primitive) -> Result<u8, GenerateError> {
    match primitive {
        Primitive::U8 => Ok(COMPACT_U8),
        Primitive::U16 => Ok(COMPACT_U16),
        Primitive::U32 => Ok(COMPACT_U32),
        Primitive::U64 => Ok(COMPACT_U64),
        Primitive::U128 => Ok(COMPACT_U128),
        Primitive::U256 => Ok(COMPACT_U256),
        Primitive::Bool
        | Primitive::Char
        | Primitive::Str
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64
        | Primitive::I128
        | Primitive::I256 => Err(GenerateError::InvalidCompactPrimitive),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proof::wire::ProofTypeDef;

    #[test]
    fn a_bit_sequence_leaf_round_trips_through_the_proof_wire() {
        let mut bytes = [0_u8; 8];
        let mut sink = Sink::into(&mut bytes);
        assert_eq!(encode_bit_sequence(2, BitOrder::Msb0, &mut sink), Ok(()));
        let written = sink.written();
        let (definition, rest) = wire::decode_type_def(&bytes[..written]).unwrap();
        assert_eq!(definition, ProofTypeDef::BitSequence { num_bytes: 2, order: BitOrder::Msb0 });
        assert_eq!(rest, &[][..]);
    }
}
