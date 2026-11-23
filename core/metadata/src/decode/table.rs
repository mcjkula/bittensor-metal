//! The records of the workspace tables, each stored as little-endian bytes.
//!
//! The workspace is caller bytes with no alignment the type system can see, so every table is a
//! slice of byte arrays and each record converts to and from its array. Each record has a fixed
//! size and field order so workspace tables sit at deterministic offsets.

use scale::compact;

use crate::cast;
use crate::registry::field::Field;
use crate::registry::wire::{self, ViewError};
use crate::registry::{TypeDef, TypeId, TypeKind, name};

/// Bytes of a type's offset record.
pub(crate) const TYPE_OFFSET_BYTES: usize = 12;

/// Bytes of a type's summary record: two words, a pointer-wide word and four state bytes.
pub(crate) const TYPE_SUMMARY_BYTES: usize = 12 + size_of::<usize>();

/// Bytes of a composite field or tuple item record.
pub(crate) const TYPE_CHILD_BYTES: usize = 12;

/// Bytes of a transaction extension offset.
pub(crate) const EXTENSION_OFFSET_BYTES: usize = 4;

/// Bytes of a pallet directory record.
pub(crate) const DIRECTORY_PALLET_BYTES: usize = 24;

/// Bytes of a storage entry name offset.
pub(crate) const NAME_OFFSET_BYTES: usize = 8;

/// Bytes of a workspace word.
pub(crate) const WORD_BYTES: usize = 4;

/// The offset a child record stores for an absent name.
const NO_NAME: u32 = u32::MAX;

/// Every fixed-size state, at its stored index.
const SIZINGS: &[SizeClass] = &[
    SizeClass::Unvisited,
    SizeClass::Visiting,
    SizeClass::Fixed,
    SizeClass::Variable,
    SizeClass::Overflow,
    SizeClass::ZeroIndexed,
];

/// Where one type sits in the metadata: its entry, and the extent of its definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeOffset {
    /// Offset of the type's entry: its id, path, parameters, definition and documentation.
    pub entry_offset: u32,
    /// Offset of the type's definition.
    pub definition_offset: u32,
    /// Offset just past the type's definition.
    pub definition_end: u32,
}

impl TypeOffset {
    /// The record of a type the registry has not yet declared.
    pub(crate) const UNSET: Self =
        Self { entry_offset: u32::MAX, definition_offset: 0, definition_end: 0 };

    /// Reads a record.
    pub(crate) const fn from_wire(wire: [u8; TYPE_OFFSET_BYTES]) -> Self {
        let [e0, e1, e2, e3, d0, d1, d2, d3, n0, n1, n2, n3] = wire;
        Self {
            entry_offset: u32::from_le_bytes([e0, e1, e2, e3]),
            definition_offset: u32::from_le_bytes([d0, d1, d2, d3]),
            definition_end: u32::from_le_bytes([n0, n1, n2, n3]),
        }
    }

    /// Writes the record.
    pub(crate) const fn to_wire(self) -> [u8; TYPE_OFFSET_BYTES] {
        let [e0, e1, e2, e3] = self.entry_offset.to_le_bytes();
        let [d0, d1, d2, d3] = self.definition_offset.to_le_bytes();
        let [n0, n1, n2, n3] = self.definition_end.to_le_bytes();
        [e0, e1, e2, e3, d0, d1, d2, d3, n0, n1, n2, n3]
    }
}

/// How far the fixed-size analysis has come for one type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SizeClass {
    /// Not yet reached.
    Unvisited = 0,
    /// On the analysis stack.
    Visiting = 1,
    /// Encodes in a fixed number of bytes.
    Fixed = 2,
    /// Encodes in a number of bytes that depends on the value.
    Variable = 3,
    /// Its fixed size overflows `usize`.
    Overflow = 4,
    /// Encodes in zero bytes and owns a zero-reachability row.
    ZeroIndexed = 5,
}

impl SizeClass {
    /// Returns the stored index of the state.
    const fn code(self) -> u8 {
        #[expect(
            clippy::as_conversions,
            reason = "const fn: the discriminant of a fieldless enum is its stored index"
        )]
        let code = self as u8;
        code
    }
}

/// The decoded summary of one type: its kind, its kind's data and its fixed-size analysis.
///
/// `data0`, `data1` and `data2` mean, by kind: a composite or tuple keeps its child count and
/// first child; a variant its variant count, first variant record and first variant child; a
/// sequence and a compact the inner type; an array its length and element type; a primitive its
/// index; a bit sequence its store and order types. `data2` keeps the fixed size of a fixed type
/// and the row of a zero-indexed one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeSummary {
    /// The first datum of the kind.
    pub data0: u32,
    /// The second datum of the kind.
    pub data1: u32,
    /// The variant child start, the fixed size or the zero-reachability row.
    pub data2: usize,
    /// The definition kind.
    pub kind: TypeKind,
    /// Levels the fixed-size analysis descended below this type.
    pub fixed_depth: u8,
    /// The fixed-size state.
    pub fixed_state: SizeClass,
    /// Zero when the type is not reachable from an extrinsic; otherwise its marker and depth.
    pub accessible: u8,
}

impl TypeSummary {
    /// The summary of `definition`, whose children start at `child_start`.
    pub(crate) fn new(definition: &TypeDef<'_>, child_start: u32) -> Self {
        let (data0, data1) = match *definition {
            TypeDef::Composite(fields) => (fields.len(), child_start),
            TypeDef::Variant(variants) => (variants.len(), 0),
            TypeDef::Sequence(ty) | TypeDef::Compact(ty) => (ty.get(), 0),
            TypeDef::Array { len, ty } => (len, ty.get()),
            TypeDef::Tuple(items) => (items.len(), child_start),
            TypeDef::Primitive(primitive) => (u32::from(primitive.code()), 0),
            TypeDef::BitSequence(bits) => (bits.store_type.get(), bits.order_type.get()),
        };
        Self {
            data0,
            data1,
            data2: 0,
            kind: definition.kind(),
            fixed_depth: 0,
            fixed_state: SizeClass::Unvisited,
            accessible: 0,
        }
    }

    /// Reads a record.
    pub(crate) fn decode(wire: &[u8; TYPE_SUMMARY_BYTES]) -> Result<Self, ViewError> {
        let [a0, a1, a2, a3, b0, b1, b2, b3, data2 @ .., kind, fixed_depth, state, accessible] =
            *wire;
        let Some(kind) = TypeKind::try_from_index(kind) else { return Err(ViewError::Malformed) };
        let Some(&fixed_state) = SIZINGS.get(usize::from(state)) else {
            return Err(ViewError::Malformed);
        };
        Ok(Self {
            data0: u32::from_le_bytes([a0, a1, a2, a3]),
            data1: u32::from_le_bytes([b0, b1, b2, b3]),
            data2: usize::from_le_bytes(data2),
            kind,
            fixed_depth,
            fixed_state,
            accessible,
        })
    }

    /// Returns whether the type may encode in zero bytes and share a zero-reachability row.
    pub(crate) const fn zero_candidate(&self) -> bool {
        matches!(self.kind, TypeKind::Composite | TypeKind::Tuple | TypeKind::Array)
    }

    /// Returns the children the zero-size analysis follows.
    pub(crate) const fn zero_child_count(&self) -> u32 {
        match self.kind {
            TypeKind::Composite | TypeKind::Tuple => self.data0,
            TypeKind::Array => {
                if self.data0 == 0 {
                    0
                } else {
                    1
                }
            }
            TypeKind::Variant
            | TypeKind::Sequence
            | TypeKind::Primitive
            | TypeKind::Compact
            | TypeKind::BitSequence => 0,
        }
    }

    /// Returns the fixed size: zero for a zero-indexed type, whose `data2` holds its row.
    pub(crate) const fn fixed_len(&self) -> usize {
        match self.fixed_state {
            SizeClass::ZeroIndexed => 0,
            SizeClass::Unvisited
            | SizeClass::Visiting
            | SizeClass::Fixed
            | SizeClass::Variable
            | SizeClass::Overflow => self.data2,
        }
    }

    /// Writes the record.
    pub(crate) const fn to_wire(self) -> [u8; TYPE_SUMMARY_BYTES] {
        let mut wire = [0_u8; TYPE_SUMMARY_BYTES];
        let [a0, a1, a2, a3, b0, b1, b2, b3, data2 @ .., kind, fixed_depth, state, accessible] =
            &mut wire;
        [*a0, *a1, *a2, *a3] = self.data0.to_le_bytes();
        [*b0, *b1, *b2, *b3] = self.data1.to_le_bytes();
        *data2 = self.data2.to_le_bytes();
        *kind = self.kind.code();
        *fixed_depth = self.fixed_depth;
        *state = self.fixed_state.code();
        *accessible = self.accessible;
        wire
    }
}

/// One composite field or tuple item: its type and the compact-prefixed offsets of its names in
/// the metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeChild {
    /// The child's type.
    pub type_id: u32,
    /// Offset of the compact-length-prefixed field name, or [`NO_NAME`].
    pub name_offset: u32,
    /// Offset of the compact-length-prefixed type name, or [`NO_NAME`].
    pub type_name_offset: u32,
}

impl TypeChild {
    /// The record of the field `field` of `metadata`.
    pub(crate) fn field(metadata: &[u8], field: &Field<'_>) -> Result<Self, ViewError> {
        let name_offset = encoded_name(metadata, field.name)?;
        let type_name_offset = encoded_name(metadata, field.type_name)?;
        Ok(Self { type_id: field.ty.get(), name_offset, type_name_offset })
    }

    /// The record of the tuple item `ty`.
    pub(crate) const fn item(ty: TypeId) -> Self {
        Self { type_id: ty.get(), name_offset: NO_NAME, type_name_offset: NO_NAME }
    }

    /// Reads a record.
    pub(crate) const fn from_wire(wire: [u8; TYPE_CHILD_BYTES]) -> Self {
        let [t0, t1, t2, t3, n0, n1, n2, n3, o0, o1, o2, o3] = wire;
        Self {
            type_id: u32::from_le_bytes([t0, t1, t2, t3]),
            name_offset: u32::from_le_bytes([n0, n1, n2, n3]),
            type_name_offset: u32::from_le_bytes([o0, o1, o2, o3]),
        }
    }

    /// Returns the field the record describes.
    pub(crate) fn to_field(self, metadata: &[u8]) -> Result<Field<'_>, ViewError> {
        Ok(Field {
            name: decoded_name(metadata, self.name_offset)?,
            ty: TypeId::new(self.type_id),
            type_name: decoded_name(metadata, self.type_name_offset)?,
        })
    }

    /// Writes the record.
    pub(crate) const fn to_wire(self) -> [u8; TYPE_CHILD_BYTES] {
        let [t0, t1, t2, t3] = self.type_id.to_le_bytes();
        let [n0, n1, n2, n3] = self.name_offset.to_le_bytes();
        let [o0, o1, o2, o3] = self.type_name_offset.to_le_bytes();
        [t0, t1, t2, t3, n0, n1, n2, n3, o0, o1, o2, o3]
    }
}

/// The offset of a name in the metadata and its hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NameOffset {
    /// Offset of the encoded name.
    pub byte_offset: u32,
    /// Hash of the name.
    pub name_hash: u32,
}

impl NameOffset {
    /// The record of `name`, encoded at `offset`.
    pub(crate) fn try_new(offset: usize, name: &[u8]) -> Result<Self, ViewError> {
        let Ok(byte_offset) = u32::try_from(offset) else { return Err(ViewError::Malformed) };
        Ok(Self { byte_offset, name_hash: name::hash(name) })
    }

    /// Reads a record.
    pub(crate) const fn from_wire(wire: [u8; NAME_OFFSET_BYTES]) -> Self {
        let [o0, o1, o2, o3, h0, h1, h2, h3] = wire;
        Self {
            byte_offset: u32::from_le_bytes([o0, o1, o2, o3]),
            name_hash: u32::from_le_bytes([h0, h1, h2, h3]),
        }
    }

    /// Orders records by hash, then by offset.
    pub(crate) fn sort_key(wire: [u8; NAME_OFFSET_BYTES]) -> u64 {
        let record = Self::from_wire(wire);
        (u64::from(record.name_hash) << u32::BITS) | u64::from(record.byte_offset)
    }

    /// Writes the record.
    pub(crate) const fn to_wire(self) -> [u8; NAME_OFFSET_BYTES] {
        let [o0, o1, o2, o3] = self.byte_offset.to_le_bytes();
        let [h0, h1, h2, h3] = self.name_hash.to_le_bytes();
        [o0, o1, o2, o3, h0, h1, h2, h3]
    }
}

/// One pallet of the directory: its name, its call type, where its storage offsets end and its
/// index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DirectoryPallet {
    /// Offset and hash of the pallet name.
    pub name: NameOffset,
    /// The pallet's call type, if it has calls.
    pub calls_ty: Option<TypeId>,
    /// End of the pallet's storage offsets among every pallet's.
    pub storage_end: u32,
    /// The pallet index.
    pub index: u8,
}

impl DirectoryPallet {
    /// Reads a record.
    pub(crate) const fn from_wire(wire: &[u8; DIRECTORY_PALLET_BYTES]) -> Self {
        let [
            o0,
            o1,
            o2,
            o3,
            h0,
            h1,
            h2,
            h3,
            c0,
            c1,
            c2,
            c3,
            present,
            _,
            _,
            _,
            s0,
            s1,
            s2,
            s3,
            index,
            _,
            _,
            _,
        ] = *wire;
        let calls_ty = if present == 0 {
            None
        } else {
            Some(TypeId::new(u32::from_le_bytes([c0, c1, c2, c3])))
        };
        Self {
            name: NameOffset::from_wire([o0, o1, o2, o3, h0, h1, h2, h3]),
            calls_ty,
            storage_end: u32::from_le_bytes([s0, s1, s2, s3]),
            index,
        }
    }

    /// Writes the record.
    pub(crate) const fn to_wire(self) -> [u8; DIRECTORY_PALLET_BYTES] {
        let [o0, o1, o2, o3, h0, h1, h2, h3] = self.name.to_wire();
        let (calls, present) = match self.calls_ty {
            Some(ty) => (ty.get(), 1),
            None => (0, 0),
        };
        let [c0, c1, c2, c3] = calls.to_le_bytes();
        let [s0, s1, s2, s3] = self.storage_end.to_le_bytes();
        [
            o0, o1, o2, o3, h0, h1, h2, h3, c0, c1, c2, c3, present, 0, 0, 0, s0, s1, s2, s3,
            self.index, 0, 0, 0,
        ]
    }
}

/// Returns the compact-length-prefixed offset a child record stores for `name`.
fn encoded_name(metadata: &[u8], name: Option<&[u8]>) -> Result<u32, ViewError> {
    let Some(name) = name else { return Ok(NO_NAME) };
    let data_offset = wire::offset_in(metadata, name)?;
    let prefix_len = compact::byte_len(cast::widen_usize_to_u128(name.len()));
    let Some(offset) = data_offset.checked_sub(prefix_len) else {
        return Err(ViewError::Malformed);
    };
    let Some(encoded) = metadata.get(offset..) else { return Err(ViewError::Malformed) };
    let (decoded, _) = wire::bytes(encoded)?;
    if decoded.len() != name.len() {
        return Err(ViewError::Malformed);
    }
    let Ok(offset) = u32::try_from(offset) else { return Err(ViewError::Malformed) };
    if offset == NO_NAME {
        return Err(ViewError::Malformed);
    }
    Ok(offset)
}

/// Returns the name a child record stores at `offset`.
fn decoded_name(metadata: &[u8], offset: u32) -> Result<Option<&[u8]>, ViewError> {
    if offset == NO_NAME {
        return Ok(None);
    }
    let Some(encoded) = metadata.get(cast::widen_u32_to_usize(offset)..) else {
        return Err(ViewError::Malformed);
    };
    let (name, _) = wire::bytes(encoded)?;
    Ok(Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::Primitive;

    #[test]
    fn every_record_round_trips_through_its_bytes() {
        let offset = TypeOffset { entry_offset: 1, definition_offset: 2, definition_end: 3 };
        assert_eq!(TypeOffset::from_wire(offset.to_wire()), offset);
        let summary = TypeSummary {
            data0: 7,
            data1: 9,
            data2: usize::MAX,
            kind: TypeKind::BitSequence,
            fixed_depth: 65,
            fixed_state: SizeClass::ZeroIndexed,
            accessible: 0x81,
        };
        assert_eq!(TypeSummary::decode(&summary.to_wire()), Ok(summary));
        let child = TypeChild { type_id: 4, name_offset: NO_NAME, type_name_offset: 5 };
        assert_eq!(TypeChild::from_wire(child.to_wire()), child);
        let name = NameOffset { byte_offset: 10, name_hash: 0xDEAD_BEEF };
        assert_eq!(NameOffset::from_wire(name.to_wire()), name);
        for calls_ty in [None, Some(TypeId::new(0)), Some(TypeId::new(u32::MAX))] {
            let pallet = DirectoryPallet { name, calls_ty, storage_end: 11, index: 255 };
            assert_eq!(DirectoryPallet::from_wire(&pallet.to_wire()), pallet);
        }
    }

    #[test]
    fn a_summary_with_an_unknown_kind_or_state_is_malformed() {
        let summary = TypeSummary::new(&TypeDef::Primitive(Primitive::U8), 0);
        let mut unknown_kind = summary.to_wire();
        unknown_kind[TYPE_SUMMARY_BYTES - 4] = 8;
        assert_eq!(TypeSummary::decode(&unknown_kind), Err(ViewError::Malformed));
        let mut unknown_state = summary.to_wire();
        unknown_state[TYPE_SUMMARY_BYTES - 2] = 6;
        assert_eq!(TypeSummary::decode(&unknown_state), Err(ViewError::Malformed));
        unknown_state[TYPE_SUMMARY_BYTES - 2] = 5;
        assert_eq!(TypeSummary::decode(&unknown_state).map(|read| read.fixed_len()), Ok(0));
    }

    #[test]
    fn child_names_lie_inside_the_metadata() {
        let metadata = b"\x08bcdef";
        let field = Field { name: Some(&metadata[1..3]), ty: TypeId::new(2), type_name: None };
        let child = TypeChild::field(metadata, &field).unwrap();
        assert_eq!(child.to_field(metadata), Ok(field));
        assert_eq!(child.to_field(&metadata[..2]), Err(ViewError::Malformed));
        assert_eq!(TypeChild::field(&metadata[2..], &field), Err(ViewError::Malformed));
        let item = TypeChild::item(TypeId::new(3));
        assert_eq!(
            item.to_field(&[]),
            Ok(Field { name: None, ty: TypeId::new(3), type_name: None })
        );
    }
}
