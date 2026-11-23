//! The record a verified proof keeps per leaf in its scratch, and the enum variants those records
//! locate.

use crate::proof::wire::{self, ProofTypeDef};
use crate::registry::TypeForm;
use crate::registry::field::Fields;
use crate::registry::variant::Variant;
use crate::registry::wire::ViewError;

/// Bytes of a leaf's type id in its record.
const TYPE_ID_BYTES: usize = 4;

/// Bytes of a leaf's offset in its record.
const OFFSET_BYTES: usize = size_of::<usize>();

/// Bytes of one record: the type id, the offset, the zero depth and padding to four bytes, the
/// layout the C API's scratch sizes count.
pub(crate) const RECORD_BYTES: usize = TYPE_ID_BYTES + OFFSET_BYTES + 4;

/// Position of the zero depth in a record.
const ZERO_DEPTH_AT: usize = TYPE_ID_BYTES + OFFSET_BYTES;

/// One leaf's record: its type id, where its encoding starts among the leaves and the levels a
/// zero-sized value of its type nests, or zero when it is not zero-sized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LeafRecord {
    /// Type id of the leaf.
    pub type_id: u32,
    /// Offset of the leaf's encoding.
    pub offset: usize,
    /// Zero depth of the leaf's type.
    pub zero_depth: u8,
}

impl LeafRecord {
    /// Reads a record.
    pub(crate) fn decode(wire: [u8; RECORD_BYTES]) -> Result<Self, ViewError> {
        let (type_id, rest) =
            wire.split_first_chunk::<TYPE_ID_BYTES>().ok_or(ViewError::Malformed)?;
        let (offset, rest) =
            rest.split_first_chunk::<OFFSET_BYTES>().ok_or(ViewError::Malformed)?;
        let &zero_depth = rest.first().ok_or(ViewError::Malformed)?;
        Ok(Self {
            type_id: u32::from_le_bytes(*type_id),
            offset: usize::from_le_bytes(*offset),
            zero_depth,
        })
    }

    /// Writes the record.
    pub(crate) fn to_wire(self) -> [u8; RECORD_BYTES] {
        let mut wire = [0_u8; RECORD_BYTES];
        let parts = self.type_id.to_le_bytes().into_iter().chain(self.offset.to_le_bytes());
        // reason: the record is a fixed layout of fixed-width parts.
        for (slot, byte) in wire.iter_mut().zip(parts.chain([self.zero_depth])) {
            *slot = byte;
        }
        wire
    }
}

/// The variants of an enum in a verified proof: one leaf per variant, located by the records of
/// its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProofVariants<'bytes> {
    /// The encoded leaves.
    leaves: &'bytes [u8],
    /// The records of the enum's leaves, in index order.
    records: &'bytes [[u8; RECORD_BYTES]],
    /// Number of records.
    count: u32,
    /// First synthetic type id.
    synthetic_start: u32,
}

impl<'bytes> ProofVariants<'bytes> {
    /// The variants the `records` of `leaves` locate.
    pub(crate) fn try_new(
        leaves: &'bytes [u8],
        records: &'bytes [[u8; RECORD_BYTES]],
        synthetic_start: u32,
    ) -> Result<Self, ViewError> {
        let Ok(count) = u32::try_from(records.len()) else { return Err(ViewError::Malformed) };
        Ok(Self { leaves, records, count, synthetic_start })
    }

    /// Returns the number of variants.
    pub const fn len(&self) -> u32 {
        self.count
    }

    /// Returns whether the enum has no variant.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Returns an iterator over the variants in index order.
    pub const fn iter(&self) -> ProofVariantIter<'bytes> {
        ProofVariantIter { variants: *self, position: 0 }
    }

    /// Returns the variant at `position`.
    fn at(&self, position: usize) -> Option<Result<Variant<'bytes>, ViewError>> {
        let wire = self.records.get(position)?;
        Some(LeafRecord::decode(*wire).and_then(|record| self.variant(record)))
    }

    /// Returns the variant the leaf of `record` holds.
    fn variant(&self, record: LeafRecord) -> Result<Variant<'bytes>, ViewError> {
        let entry = wire::entry_at(self.leaves, record.offset)?;
        let ProofTypeDef::Enumeration(enumeration) = entry.type_def else {
            return Err(ViewError::Malformed);
        };
        let Ok(index) = u8::try_from(enumeration.index) else { return Err(ViewError::Malformed) };
        let form = TypeForm::Proof(self.synthetic_start);
        let fields = enumeration.fields;
        let fields = Fields::from_parts(fields.len(), fields.bytes(), form);
        Ok(Variant { index, name: enumeration.name, fields })
    }
}

/// Iterator over [`ProofVariants`], returned by [`ProofVariants::iter`].
#[derive(Debug, Clone)]
pub struct ProofVariantIter<'bytes> {
    /// The variants.
    variants: ProofVariants<'bytes>,
    /// Position of the next variant.
    position: usize,
}

impl<'bytes> Iterator for ProofVariantIter<'bytes> {
    type Item = Result<Variant<'bytes>, ViewError>;

    fn next(&mut self) -> Option<Self::Item> {
        let variant = self.variants.at(self.position)?;
        self.position = self.position.saturating_add(1);
        Some(variant)
    }
}

impl<'bytes> IntoIterator for &ProofVariants<'bytes> {
    type Item = Result<Variant<'bytes>, ViewError>;
    type IntoIter = ProofVariantIter<'bytes>;

    fn into_iter(self) -> ProofVariantIter<'bytes> {
        self.iter()
    }
}

/// Sets the zero depth of a record.
pub(crate) const fn store_zero_depth(zero_depth: u8, wire: &mut [u8; RECORD_BYTES]) {
    wire[ZERO_DEPTH_AT] = zero_depth;
}
