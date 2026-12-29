//! The record a verified proof keeps per leaf in its scratch, and the enum variants those records
//! locate.

use core::cmp::Ordering;

use crate::cast;
use crate::proof::wire;
use crate::registry::TypeForm;
use crate::registry::field::Fields;
use crate::registry::variant::Variant;
use crate::registry::wire::ViewError;

/// Bytes of a leaf's type id in its record.
const TYPE_ID_BYTES: usize = 4;

/// Bytes of a leaf's offset in its record.
const OFFSET_BYTES: usize = 4;

/// Bytes of one record: the type id, the 32-bit leaf offset, and the packed zero-depth flags byte.
pub(crate) const RECORD_BYTES: usize = TYPE_ID_BYTES + OFFSET_BYTES + 1;

/// Low 7 bits of the flags byte holding the zero-sized nesting depth (`0..=65`).
pub(crate) const ZERO_DEPTH_MASK: u8 = 0x7F;

/// High bit of the flags byte marking a zero-sized leaf that contains a `mode` field.
pub(crate) const ZERO_HAS_MODE: u8 = 0x80;

/// One leaf's record: its type id, where its encoding starts among the leaves and the packed
/// zero-depth and `mode`-presence flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LeafRecord {
    /// Type id of the leaf.
    pub type_id: u32,
    /// Offset of the leaf's encoding.
    pub offset: u32,
    /// Packed zero depth (bits `0..7`) and `ZERO_HAS_MODE` flag (bit `7`).
    pub zero_depth_flags: u8,
}

impl LeafRecord {
    /// Reads a record.
    pub(crate) const fn from_wire(wire: [u8; RECORD_BYTES]) -> Self {
        let [t0, t1, t2, t3, o0, o1, o2, o3, zero_depth_flags] = wire;
        Self {
            type_id: u32::from_le_bytes([t0, t1, t2, t3]),
            offset: u32::from_le_bytes([o0, o1, o2, o3]),
            zero_depth_flags,
        }
    }

    /// Writes the record.
    pub(crate) const fn to_wire(self) -> [u8; RECORD_BYTES] {
        let [t0, t1, t2, t3] = self.type_id.to_le_bytes();
        let [o0, o1, o2, o3] = self.offset.to_le_bytes();
        [t0, t1, t2, t3, o0, o1, o2, o3, self.zero_depth_flags]
    }

    /// Returns the leaf offset widened to `usize`.
    pub(crate) const fn offset_usize(self) -> usize {
        cast::widen_u32_to_usize(self.offset)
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

    /// Returns the variant with `index`, probing the direct slot `min(index, len - 1)` first (O(1)
    /// for dense enums) and falling back to binary search over the strictly ascending prefix.
    // reason: stack-frame barrier keeping proof-variant binary-search locals off indexed
    // `Variants::by_index` calls on Cortex-M33.
    #[inline(never)]
    pub(crate) fn by_index(&self, index: u8) -> Result<Option<Variant<'bytes>>, ViewError> {
        let Some(last) = self.records.len().checked_sub(1) else { return Ok(None) };
        let direct = usize::from(index).min(last);
        let &direct_wire = self.records.get(direct).ok_or(ViewError::Malformed)?;
        let candidate = self.variant(LeafRecord::from_wire(direct_wire))?;
        match candidate.index.cmp(&index) {
            Ordering::Equal => return Ok(Some(candidate)),
            Ordering::Less => return Ok(None),
            Ordering::Greater => {}
        }
        let mut low: usize = 0;
        let mut high = direct;
        // Bound: each pass halves `high - low` until `low == high` or `index` is found.
        while low < high {
            let mid = low.saturating_add(high.saturating_sub(low) / 2);
            let &wire = self.records.get(mid).ok_or(ViewError::Malformed)?;
            let variant = self.variant(LeafRecord::from_wire(wire))?;
            match variant.index.cmp(&index) {
                Ordering::Equal => return Ok(Some(variant)),
                Ordering::Less => low = mid.saturating_add(1),
                Ordering::Greater => high = mid,
            }
        }
        Ok(None)
    }

    /// Returns the variant at `position`.
    fn at(&self, position: usize) -> Option<Result<Variant<'bytes>, ViewError>> {
        let wire = self.records.get(position)?;
        Some(self.variant(LeafRecord::from_wire(*wire)))
    }

    /// Returns the variant the leaf of `record` holds.
    #[inline]
    fn variant(&self, record: LeafRecord) -> Result<Variant<'bytes>, ViewError> {
        let enumeration = wire::enumeration_at(self.leaves, record.offset_usize())?;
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

    // laws: unverified -- indexes slice tail via core::slice::get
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

/// Returns the packed zero-depth flags byte of a record.
pub(crate) const fn zero_depth_flags(wire: [u8; RECORD_BYTES]) -> u8 {
    let [.., flags] = wire;
    flags
}

/// Sets the packed zero-depth flags byte of a record.
pub(crate) const fn store_zero_depth(zero_depth_flags: u8, wire: &mut [u8; RECORD_BYTES]) {
    let [.., flags] = wire;
    *flags = zero_depth_flags;
}
