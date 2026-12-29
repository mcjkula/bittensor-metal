//! Variants of an enum: a name, fields and a one-byte index.
//!
//! A decoded metadata keeps one record per variant in its workspace, in index order, so that a
//! variant is found by index with a binary search and by name with a hash comparison.

use core::mem;

use crate::cast;
use crate::proof::record::{ProofVariantIter, ProofVariants};
use crate::registry::StoredTypeIds;
use crate::registry::field::{self, Fields};
use crate::registry::name::{self, NameScratch};
use crate::registry::sequence::{Counted, CountedIter, Element};
use crate::registry::wire::{self, ViewError};

/// Words of the 256-bit variant index bit set.
const INDEX_WORDS: usize = 8;

/// Bits per word of the variant index bit set.
const WORD_BITS: u8 = 32;

/// Bytes of one [`VariantRecord`] in the workspace.
pub(crate) const VARIANT_RECORD_BYTES: usize = 8;

/// Bits of the hash a variant record shifts above the index.
const RECORD_HASH_SHIFT: u32 = u8::BITS;

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// Scratch for the variant names and then each variant's field names, and the records to write
/// in index order, which index the variants of one enum while it is decoded.
#[derive(Debug)]
pub(crate) struct VariantIndexing<'scratch, 'names, 'bytes> {
    /// Scratch for the names.
    pub names: &'scratch mut NameScratch<'names, 'bytes>,
    /// One record per variant.
    pub records: &'scratch mut [[u8; VARIANT_RECORD_BYTES]],
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One variant: its index, its name and its fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variant<'bytes> {
    /// The index that encodes the variant.
    pub index: u8,
    /// Name of the variant.
    pub name: &'bytes [u8],
    /// Fields of the variant.
    pub fields: Fields<'bytes>,
}

impl<'bytes> Element<'bytes> for Variant<'bytes> {
    type Context = u32;
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: u32) -> Result<(Self, &'bytes [u8]), ViewError> {
        decode_one(input, context, None)
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// The variants of an enum: the wire sequence alone, indexed by a decoded metadata, or the leaves
/// of a verified proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variants<'bytes> {
    /// The wire sequence alone.
    Wire(Counted<'bytes, Variant<'bytes>>),
    /// Indexed by the records of a decoded metadata.
    Indexed(IndexedVariants<'bytes>),
    /// The variant leaves of a verified RFC-0078 proof.
    Proof(ProofVariants<'bytes>),
}

impl<'bytes> Variants<'bytes> {
    /// Returns the number of variants.
    #[must_use]
    pub const fn len(&self) -> u32 {
        match self {
            Self::Wire(wire) => wire.len(),
            Self::Indexed(indexed) => indexed.wire.len(),
            Self::Proof(proof) => proof.len(),
        }
    }

    /// Returns whether the enum has no variant.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns an iterator over the variants: in wire order, or in index order for a proof.
    #[must_use]
    pub const fn iter(&self) -> VariantIter<'bytes> {
        match self {
            Self::Wire(wire) => VariantIter::Counted(wire.iter()),
            Self::Indexed(indexed) => VariantIter::Counted(indexed.wire.iter()),
            Self::Proof(proof) => VariantIter::Proof(proof.iter()),
        }
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the variant named `name`, if the enum has one.
    pub fn by_name(&self, name: &[u8]) -> Result<Option<Variant<'bytes>>, ViewError> {
        match self {
            Self::Indexed(indexed) => indexed.by_name(name),
            Self::Wire(_) | Self::Proof(_) => self.find_by_name_linear(name),
        }
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the variant with `index`, if the enum has one.
    pub fn by_index(&self, index: u8) -> Result<Option<Variant<'bytes>>, ViewError> {
        match self {
            Self::Indexed(indexed) => indexed.by_index(index),
            Self::Proof(proof) => proof.by_index(index),
            Self::Wire(_) => self.find_by_index_linear(index),
        }
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the index of the variant named `name`, if the enum has one, without decoding its
    /// fields or documentation when indexed.
    pub fn index_by_name(&self, name: &[u8]) -> Result<Option<u8>, ViewError> {
        match self {
            Self::Indexed(indexed) => indexed.index_by_name(name),
            Self::Wire(_) | Self::Proof(_) => {
                Ok(self.find_by_name_linear(name)?.map(|variant| variant.index))
            }
        }
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the name of the variant with `index`, if the enum has one, without decoding its
    /// fields or documentation when indexed.
    pub fn name_by_index(&self, index: u8) -> Result<Option<&'bytes [u8]>, ViewError> {
        match self {
            Self::Indexed(indexed) => indexed.name_by_index(index),
            Self::Proof(proof) => Ok(proof.by_index(index)?.map(|variant| variant.name)),
            Self::Wire(_) => Ok(self.find_by_index_linear(index)?.map(|variant| variant.name)),
        }
    }

    /// Scans wire or proof variants linearly for `name` out of line so its iterator frame does
    /// not bloat indexed lookups.
    // reason: keeps the 120-byte `VariantIter` frame off indexed `Variants::by_name` calls on
    // Cortex-M33 (PR2).
    #[inline(never)]
    fn find_by_name_linear(&self, name: &[u8]) -> Result<Option<Variant<'bytes>>, ViewError> {
        find(self.iter(), |variant| variant.name == name)
    }

    /// Scans wire or proof variants linearly for `index` out of line so its iterator frame does
    /// not bloat indexed lookups.
    // reason: keeps the 120-byte `VariantIter` frame off indexed `Variants::by_index` calls on
    // Cortex-M33 (PR2).
    #[inline(never)]
    fn find_by_index_linear(&self, index: u8) -> Result<Option<Variant<'bytes>>, ViewError> {
        find(self.iter(), |variant| variant.index == index)
    }
}

impl<'bytes> IntoIterator for &Variants<'bytes> {
    type Item = Result<Variant<'bytes>, ViewError>;
    type IntoIter = VariantIter<'bytes>;

    fn into_iter(self) -> VariantIter<'bytes> {
        self.iter()
    }
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// Iterator over [`Variants`], returned by [`Variants::iter`].
#[derive(Debug)]
pub enum VariantIter<'bytes> {
    /// Over a wire sequence.
    Counted(CountedIter<'bytes, Variant<'bytes>>),
    /// Over the variant leaves of a proof.
    Proof(ProofVariantIter<'bytes>),
}

impl<'bytes> Iterator for VariantIter<'bytes> {
    type Item = Result<Variant<'bytes>, ViewError>;

    // laws: unverified -- indexes slice tail via core::slice::get
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Counted(counted) => counted.next(),
            Self::Proof(proof) => proof.next(),
        }
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// The variants of an enum in a decoded metadata: the wire sequence and the records that index it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexedVariants<'bytes> {
    /// The whole metadata.
    metadata: &'bytes [u8],
    /// The variants.
    wire: Counted<'bytes, Variant<'bytes>>,
    /// One record per variant, in index order.
    records: &'bytes [[u8; VARIANT_RECORD_BYTES]],
    /// Field types of every variant from this enum's first, in index order.
    children: StoredTypeIds<'bytes>,
}

impl<'bytes> IndexedVariants<'bytes> {
    /// The variants `wire` of `metadata`, indexed by `records` and `children`.
    pub(crate) const fn new(
        metadata: &'bytes [u8],
        wire: &Counted<'bytes, Variant<'bytes>>,
        records: &'bytes [[u8; VARIANT_RECORD_BYTES]],
        children: StoredTypeIds<'bytes>,
    ) -> Self {
        Self { metadata, wire: *wire, records, children }
    }

    /// Returns the wire sequence.
    #[must_use]
    pub const fn wire(&self) -> Counted<'bytes, Variant<'bytes>> {
        self.wire
    }

    // laws: unverified -- iterates slice elements via core::slice::Iter
    /// Returns the variant named `name`, if the enum has one.
    pub fn by_name(&self, name: &[u8]) -> Result<Option<Variant<'bytes>>, ViewError> {
        let hash = name::hash(name) & (u32::MAX >> RECORD_HASH_SHIFT);
        for &wire in self.records {
            let record = VariantRecord::from_wire(wire);
            if record.hash() != hash {
                continue;
            }
            let (candidate, rest) = wire::text(self.variant_bytes(record)?)?;
            if candidate != name {
                continue;
            }
            let (variant, _) = decode_after_name_unchecked(rest, self.wire.context(), candidate)?;
            if variant.index != record.index() {
                return Err(ViewError::Malformed);
            }
            return Ok(Some(variant));
        }
        Ok(None)
    }

    // laws: unverified -- iterates slice elements via core::slice::Iter
    /// Returns the index of the variant named `name`, if the enum has one, reading only its
    /// indexed record and name.
    pub fn index_by_name(&self, name: &[u8]) -> Result<Option<u8>, ViewError> {
        let hash = name::hash(name) & (u32::MAX >> RECORD_HASH_SHIFT);
        for &wire in self.records {
            let record = VariantRecord::from_wire(wire);
            if record.hash() != hash {
                continue;
            }
            let (candidate, _) = wire::text(self.variant_bytes(record)?)?;
            if candidate == name {
                return Ok(Some(record.index()));
            }
        }
        Ok(None)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the name of the variant with `index`, if the enum has one, reading only its
    /// indexed record and name.
    pub fn name_by_index(&self, index: u8) -> Result<Option<&'bytes [u8]>, ViewError> {
        let Some(position) = self.position_of(index) else { return Ok(None) };
        let Some(&wire) = self.records.get(position) else { return Err(ViewError::Malformed) };
        let (name, _) = wire::text(self.variant_bytes(VariantRecord::from_wire(wire))?)?;
        Ok(Some(name))
    }

    /// Returns the number of indexed variant records.
    pub(crate) const fn record_count(&self) -> usize {
        self.records.len()
    }

    /// Returns the variant at sorted `position` of the indexed records without re-validating
    /// field or variant documentation UTF-8 (already verified when metadata opened).
    pub(crate) fn at_position(&self, position: usize) -> Result<Variant<'bytes>, ViewError> {
        let Some(&wire) = self.records.get(position) else { return Err(ViewError::Malformed) };
        let record = VariantRecord::from_wire(wire);
        let (name, rest) = wire::bytes(self.variant_bytes(record)?)?;
        let (fields, rest) = field::decode_fields_unchecked(rest, self.wire.context())?;
        let (index, _) = wire::byte(rest)?;
        if index != record.index() {
            return Err(ViewError::Malformed);
        }
        Ok(Variant { index, name, fields })
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the variant with `index`, if the enum has one.
    pub fn by_index(&self, index: u8) -> Result<Option<Variant<'bytes>>, ViewError> {
        let Some(position) = self.position_of(index) else { return Ok(None) };
        let Some(&wire) = self.records.get(position) else { return Err(ViewError::Malformed) };
        let (name, rest) = wire::text(self.variant_bytes(VariantRecord::from_wire(wire))?)?;
        let (variant, _) = decode_after_name_unchecked(rest, self.wire.context(), name)?;
        if variant.index != index {
            return Err(ViewError::Malformed);
        }
        Ok(Some(variant))
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the field types of the variant with `index`, if the enum has one.
    pub fn child_types(&self, index: u8) -> Result<Option<StoredTypeIds<'bytes>>, ViewError> {
        let Some(position) = self.position_of(index) else { return Ok(None) };
        let mut start: usize = 0;
        let mut end: usize = 0;
        for &wire in self.records.get(..=position).unwrap_or(&[]) {
            let count = self.field_count(VariantRecord::from_wire(wire))?;
            start = end;
            let Some(next) = start.checked_add(count) else { return Err(ViewError::Malformed) };
            if next > self.children.len() {
                return Err(ViewError::Malformed);
            }
            end = next;
        }
        Ok(Some(self.children.range(start, end)?))
    }

    // laws: unverified -- iterates slice elements via core::slice::Iter
    /// Returns the field types of every variant, in index order.
    pub fn all_child_types(&self) -> Result<StoredTypeIds<'bytes>, ViewError> {
        let mut end: usize = 0;
        for &wire in self.records {
            let count = self.field_count(VariantRecord::from_wire(wire))?;
            let Some(next) = end.checked_add(count) else { return Err(ViewError::Malformed) };
            end = next;
        }
        self.children.range(0, end)
    }

    /// Returns the number of fields of the variant `record` locates.
    fn field_count(&self, record: VariantRecord) -> Result<usize, ViewError> {
        let (_, rest) = wire::bytes(self.variant_bytes(record)?)?;
        let (count, _) = wire::length(rest)?;
        Ok(cast::widen_u32_to_usize(count))
    }

    /// Returns the position of the record of `index`, by binary search.
    fn position_of(&self, index: u8) -> Option<usize> {
        let position = self.records.partition_point(|wire| record_index(*wire) < index);
        let &wire = self.records.get(position)?;
        if record_index(wire) != index {
            return None;
        }
        Some(position)
    }

    /// Returns the bytes from the variant `record` locates to the end of the wire sequence.
    fn variant_bytes(&self, record: VariantRecord) -> Result<&'bytes [u8], ViewError> {
        let offset = cast::widen_u32_to_usize(record.byte_offset);
        if offset >= self.metadata.len() {
            return Err(ViewError::Malformed);
        }
        let wire_start = self.wire.bytes().as_ptr().addr();
        let Some(wire_end) = wire_start.checked_add(self.wire.bytes().len()) else {
            return Err(ViewError::Malformed);
        };
        let Some(variant_start) = self.metadata.as_ptr().addr().checked_add(offset) else {
            return Err(ViewError::Malformed);
        };
        if variant_start < wire_start || variant_start >= wire_end {
            return Err(ViewError::Malformed);
        }
        let len = wire_end.saturating_sub(variant_start);
        let Some(after) = self.metadata.get(offset..) else { return Err(ViewError::Malformed) };
        let Some(bytes) = after.get(..len) else { return Err(ViewError::Malformed) };
        Ok(bytes)
    }
}

/// The record of one variant in the workspace: where it begins, its index and a hash of its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct VariantRecord {
    /// Position of the variant's first byte in the metadata.
    byte_offset: u32,
    /// The index in the low byte and the low 24 bits of the name hash above it.
    tag_hash: u32,
}

impl VariantRecord {
    /// Reads a record from the workspace.
    pub(crate) const fn from_wire(wire: [u8; VARIANT_RECORD_BYTES]) -> Self {
        let [o0, o1, o2, o3, t0, t1, t2, t3] = wire;
        Self {
            byte_offset: u32::from_le_bytes([o0, o1, o2, o3]),
            tag_hash: u32::from_le_bytes([t0, t1, t2, t3]),
        }
    }

    /// Returns the variant's index.
    pub(crate) const fn index(self) -> u8 {
        cast::truncate_u32_to_u8(self.tag_hash)
    }

    /// Returns the offset of the variant in the metadata.
    pub(crate) const fn byte_offset(self) -> u32 {
        self.byte_offset
    }

    /// The record of the variant at `byte_offset` with `index` and `name_hash`.
    fn new(byte_offset: u32, index: u8, name_hash: u32) -> Self {
        Self { byte_offset, tag_hash: u32::from(index) | (name_hash << RECORD_HASH_SHIFT) }
    }

    /// Writes the record to the workspace.
    const fn to_wire(self) -> [u8; VARIANT_RECORD_BYTES] {
        let [o0, o1, o2, o3] = self.byte_offset.to_le_bytes();
        let [t0, t1, t2, t3] = self.tag_hash.to_le_bytes();
        [o0, o1, o2, o3, t0, t1, t2, t3]
    }

    /// Returns the bits of the name hash the record keeps.
    const fn hash(self) -> u32 {
        self.tag_hash >> RECORD_HASH_SHIFT
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// The variants of an enum and their decode summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DecodedVariants<'bytes> {
    /// The variants.
    variants: Counted<'bytes, Variant<'bytes>>,
    /// Most fields of one variant.
    maximum_field_count: u32,
    /// Fields of all variants together.
    field_count: usize,
}

impl<'bytes> DecodedVariants<'bytes> {
    /// Returns the variants.
    pub(crate) const fn variants(&self) -> Counted<'bytes, Variant<'bytes>> {
        self.variants
    }

    /// Returns the most fields of one variant.
    pub(crate) const fn maximum_field_count(&self) -> u32 {
        self.maximum_field_count
    }

    /// Returns the fields of all variants together.
    pub(crate) const fn field_count(&self) -> usize {
        self.field_count
    }

    /// Adds the fields of one variant to the summary.
    fn count_fields(&mut self, fields: u32) -> Result<(), ViewError> {
        self.maximum_field_count = self.maximum_field_count.max(fields);
        let Some(total) = self.field_count.checked_add(cast::widen_u32_to_usize(fields)) else {
            return Err(ViewError::Malformed);
        };
        self.field_count = total;
        Ok(())
    }
}

/// Decodes one variant with its documentation. With scratch for names, its field names are
/// checked as [`field::decode_fields`] checks them.
fn decode_one<'input>(
    input: &'input [u8],
    type_count: u32,
    names: Option<&mut NameScratch<'_, '_>>,
) -> Result<(Variant<'input>, &'input [u8]), ViewError> {
    let (name, rest) = wire::text(input)?;
    decode_after_name(rest, type_count, names, name)
}

/// Decodes the rest of the variant named `name`: its fields, index and documentation.
fn decode_after_name<'bytes>(
    input: &'bytes [u8],
    type_count: u32,
    names: Option<&mut NameScratch<'_, '_>>,
    name: &'bytes [u8],
) -> Result<(Variant<'bytes>, &'bytes [u8]), ViewError> {
    let (fields, rest) = field::decode_fields(input, type_count, names)?;
    let (index, rest) = wire::byte(rest)?;
    Ok((Variant { index, name, fields }, wire::skip_strings(rest)?))
}

/// Decodes the rest of an indexed variant whose UTF-8 documentation was already validated when
/// metadata opened, preserving the trailing-documentation bounds check.
fn decode_after_name_unchecked<'bytes>(
    input: &'bytes [u8],
    type_count: u32,
    name: &'bytes [u8],
) -> Result<(Variant<'bytes>, &'bytes [u8]), ViewError> {
    let (fields, rest) = field::decode_fields_unchecked(input, type_count)?;
    let (index, rest) = wire::byte(rest)?;
    Ok((Variant { index, name, fields }, wire::skip_strings_unchecked(rest)?))
}

/// Skips a variant sequence whose UTF-8 was already validated in pass 1.
pub(crate) fn decode_variants_unchecked(
    input: &[u8],
    type_count: u32,
) -> Result<(Counted<'_, Variant<'_>>, &[u8]), ViewError> {
    let (count, start) = wire::length(input)?;
    let mut rest = start;
    for _ in 0..count {
        let (_, after_name) = wire::bytes(rest)?;
        let (field_count, mut after_fields) = wire::length(after_name)?;
        for _ in 0..field_count {
            (_, after_fields) = field::decode_unchecked(after_fields, type_count)?;
        }
        let (_, after_index) = wire::byte(after_fields)?;
        rest = wire::skip_strings_unchecked(after_index)?;
    }
    let Some(bytes) = start.get(..wire::consumed(start, rest)) else {
        return Err(ViewError::Malformed);
    };
    Ok((Counted::from_parts(count, bytes, type_count), rest))
}

/// Decodes and indexes a variant sequence during pass 2 without re-validating UTF-8 already
/// verified in pass 1.
pub(crate) fn decode_variants_for_fill<'input>(
    input: &'input [u8],
    type_count: u32,
    indexing: VariantIndexing<'_, '_, '_>,
) -> Result<(u32, &'input [u8]), ViewError> {
    let (count, start) = wire::length(input)?;
    let VariantIndexing { names, records } = indexing;
    let count_usize = cast::widen_u32_to_usize(count);
    if count_usize > names.capacity() || count_usize > records.len() {
        return Err(ViewError::Malformed);
    }
    let bytes = names.bytes();
    let (mut variant_names, mut field_names) = names.split(count_usize)?;
    let Some(records) = records.get_mut(..count_usize) else { return Err(ViewError::Malformed) };
    let mut indexes = [0_u32; INDEX_WORDS];
    let mut rest = start;
    for record in records.iter_mut() {
        let position = wire::offset_in(bytes, rest.get(..0).unwrap_or(&[]))?;
        let (name, after_name) = wire::bytes(rest)?;
        let (_, after_fields) =
            field::decode_fields_for_fill(after_name, type_count, &mut field_names, None)?;
        let (index, after_index) = wire::byte(after_fields)?;
        rest = wire::skip_strings_unchecked(after_index)?;
        mark_index(index, &mut indexes)?;
        let hash = name::hash(name);
        variant_names.add_hashed(name, hash)?;
        let Ok(position) = u32::try_from(position) else { return Err(ViewError::Malformed) };
        *record = VariantRecord::new(position, index, hash).to_wire();
    }
    variant_names.finish()?;
    order_by_index(&indexes, records);
    Ok((count, rest))
}

/// Decodes a variant sequence. With indexing, it also requires distinct variant names, indexes and
/// per-variant field names, and writes one record per variant in index order.
pub(crate) fn decode_variants<'input>(
    input: &'input [u8],
    type_count: u32,
    indexing: Option<VariantIndexing<'_, '_, '_>>,
) -> Result<(DecodedVariants<'input>, &'input [u8]), ViewError> {
    let (count, start) = wire::length(input)?;
    let mut decoded = DecodedVariants {
        variants: Counted::from_parts(count, &[], type_count),
        maximum_field_count: 0,
        field_count: 0,
    };
    let rest = match indexing {
        None => {
            let mut rest = start;
            for _ in 0..count {
                let (variant, after) = decode_one(rest, type_count, None)?;
                rest = after;
                decoded.count_fields(variant.fields.len())?;
            }
            rest
        }
        Some(indexing) => index_variants(start, count, type_count, indexing, &mut decoded)?,
    };
    let Some(bytes) = start.get(..wire::consumed(start, rest)) else {
        return Err(ViewError::Malformed);
    };
    decoded.variants = Counted::from_parts(count, bytes, type_count);
    Ok((decoded, rest))
}

/// Decodes `count` variants from `input` while checking their names and indexes and writing
/// their records.
fn index_variants<'bytes>(
    input: &'bytes [u8],
    count: u32,
    type_count: u32,
    indexing: VariantIndexing<'_, '_, '_>,
    decoded: &mut DecodedVariants<'bytes>,
) -> Result<&'bytes [u8], ViewError> {
    let VariantIndexing { names, records } = indexing;
    let count = cast::widen_u32_to_usize(count);
    if count > names.capacity() || count > records.len() {
        return Err(ViewError::Malformed);
    }
    let bytes = names.bytes();
    let (mut variant_names, mut field_names) = names.split(count)?;
    let Some(records) = records.get_mut(..count) else { return Err(ViewError::Malformed) };
    let mut indexes = [0_u32; INDEX_WORDS];
    let mut rest = input;
    for record in records.iter_mut() {
        let position = wire::offset_in(bytes, rest.get(..0).unwrap_or(&[]))?;
        let (variant, after) = decode_one(rest, type_count, Some(&mut field_names))?;
        rest = after;
        decoded.count_fields(variant.fields.len())?;
        mark_index(variant.index, &mut indexes)?;
        let hash = name::hash(variant.name);
        variant_names.add_hashed(variant.name, hash)?;
        let Ok(position) = u32::try_from(position) else { return Err(ViewError::Malformed) };
        *record = VariantRecord::new(position, variant.index, hash).to_wire();
    }
    variant_names.finish()?;
    order_by_index(&indexes, records);
    Ok(rest)
}

/// Returns the first variant of `wire` that `matches`, reading in wire order.
fn find<'bytes, F: Fn(&Variant<'bytes>) -> bool>(
    variants: VariantIter<'bytes>,
    matches: F,
) -> Result<Option<Variant<'bytes>>, ViewError> {
    for variant in variants {
        let found = variant?;
        if matches(&found) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// Returns the variant index of the record `wire`.
const fn record_index(wire: [u8; VARIANT_RECORD_BYTES]) -> u8 {
    VariantRecord::from_wire(wire).index()
}

/// Marks `index` among the seen indexes.
fn mark_index(index: u8, indexes: &mut [u32; INDEX_WORDS]) -> Result<(), ViewError> {
    let word_index = usize::from(index / WORD_BITS);
    let bit = u32::from(index % WORD_BITS);
    let Some(word) = indexes.get_mut(word_index) else { return Err(ViewError::Malformed) };
    let mask = 1_u32.wrapping_shl(bit);
    if *word & mask != 0 {
        return Err(ViewError::Malformed);
    }
    *word |= mask;
    Ok(())
}

/// Permutes `records` into index order. `indexes` marks exactly their indexes.
fn order_by_index(indexes: &[u32; INDEX_WORDS], records: &mut [[u8; VARIANT_RECORD_BYTES]]) {
    for position in 0..records.len() {
        // Bound: each swap places one record at its final rank, at most `records.len()` swaps total.
        loop {
            let Some(&current) = records.get(position) else { return };
            let rank = rank_of(indexes, VariantRecord::from_wire(current).index());
            if rank == position {
                break;
            }
            let Ok([here, there]) = records.get_disjoint_mut([position, rank]) else { return };
            mem::swap(here, there);
        }
    }
}

/// Returns the number of marked indexes below `index`.
fn rank_of(indexes: &[u32; INDEX_WORDS], index: u8) -> usize {
    let word_index = usize::from(index / WORD_BITS);
    let bit = u32::from(index % WORD_BITS);
    let mut rank: u32 = 0;
    for &word in indexes.get(..word_index).unwrap_or(&[]) {
        rank = rank.saturating_add(word.count_ones());
    }
    if let Some(&word) = indexes.get(word_index) {
        let lower_mask = 1_u32.wrapping_shl(bit).saturating_sub(1);
        rank = rank.saturating_add((word & lower_mask).count_ones());
    }
    cast::widen_u32_to_usize(rank)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One variant `one` at index 7.
    const ONE: [u8; 7] = [12, b'o', b'n', b'e', 0, 7, 0];

    /// [`ONE`] followed by a variant `forged` that no wire sequence spans.
    const FORGED: [u8; 17] =
        [12, b'o', b'n', b'e', 0, 7, 0, 24, b'f', b'o', b'r', b'g', b'e', b'd', 0, 7, 0];

    /// The variants `high` at 200 and `low` at 3, in wire order.
    const SPARSE: [u8; 15] = [16, b'h', b'i', b'g', b'h', 0, 200, 0, 12, b'l', b'o', b'w', 0, 3, 0];

    /// Two variants whose name hashes keep the same 24 bits.
    const COLLIDING: [u8; 20] = [
        24, b'v', b'5', b'8', b'8', b'2', b'9', 0, 8, 0, 24, b'v', b'6', b'0', b'7', b'5', b'4', 0,
        3, 0,
    ];

    fn indexed<'bytes>(
        metadata: &'bytes [u8],
        wire: &'bytes [u8],
        count: u32,
        records: &'bytes [[u8; VARIANT_RECORD_BYTES]],
    ) -> IndexedVariants<'bytes> {
        let variants = Counted::from_parts(count, wire, 0);
        IndexedVariants::new(metadata, &variants, records, StoredTypeIds::EMPTY)
    }

    fn record(offset: u32, index: u8, variant_name: &[u8]) -> [u8; VARIANT_RECORD_BYTES] {
        VariantRecord::new(offset, index, name::hash(variant_name)).to_wire()
    }

    fn name_at<'bytes>(variants: &IndexedVariants<'bytes>, index: u8) -> Option<&'bytes [u8]> {
        variants.by_index(index).unwrap().map(|variant| variant.name)
    }

    #[test]
    fn indexed_variants_cover_empty_one_and_missing_variants() {
        let empty = indexed(&[], &[], 0, &[]);
        assert_eq!(empty.by_index(0), Ok(None));
        assert_eq!(empty.by_name(b"missing"), Ok(None));
        let one_records = [record(0, 7, b"one")];
        let one = indexed(&ONE, &ONE, 1, &one_records);
        assert_eq!(name_at(&one, 7), Some(&b"one"[..]));
        assert_eq!(one.by_index(6), Ok(None));
        assert_eq!(one.by_name(b"one").unwrap().unwrap().index, 7);
        assert_eq!(one.by_name(b"missing"), Ok(None));
    }

    #[test]
    fn indexed_variants_reject_truncated_forged_and_mistagged_records() {
        let one_records = [record(0, 7, b"one")];
        let truncated = indexed(&ONE[..6], &ONE, 1, &one_records);
        assert_eq!(truncated.by_index(7), Err(ViewError::Malformed));
        assert_eq!(truncated.by_name(b"one"), Err(ViewError::Malformed));
        let forged_records = [record(7, 7, b"forged")];
        let forged = indexed(&FORGED, &FORGED[..7], 1, &forged_records);
        assert_eq!(forged.by_index(7), Err(ViewError::Malformed));
        assert_eq!(forged.by_name(b"forged"), Err(ViewError::Malformed));
        let mistagged_records = [record(0, 8, b"one")];
        let mistagged = indexed(&ONE, &ONE, 1, &mistagged_records);
        assert_eq!(mistagged.by_index(8), Err(ViewError::Malformed));
        assert_eq!(mistagged.by_name(b"one"), Err(ViewError::Malformed));
    }

    #[test]
    fn indexed_variants_find_sparse_and_colliding_variants() {
        let sparse_records = [record(8, 3, b"low"), record(0, 200, b"high")];
        let sparse = indexed(&SPARSE, &SPARSE, 2, &sparse_records);
        assert_eq!(name_at(&sparse, 3), Some(&b"low"[..]));
        assert_eq!(name_at(&sparse, 200), Some(&b"high"[..]));
        assert_eq!(sparse.by_index(4), Ok(None));
        assert_eq!(sparse.by_name(b"high").unwrap().unwrap().index, 200);
        let colliding_records = [record(10, 3, b"v60754"), record(0, 8, b"v58829")];
        let [first, second] = colliding_records.map(VariantRecord::from_wire);
        assert_eq!(first.hash(), second.hash());
        let colliding = indexed(&COLLIDING, &COLLIDING, 2, &colliding_records);
        assert_eq!(colliding.by_name(b"v58829").unwrap().unwrap().index, 8);
        assert_eq!(colliding.by_name(b"v60754").unwrap().unwrap().index, 3);
        assert_eq!(name_at(&colliding, 8), Some(&b"v58829"[..]));
        assert_eq!(name_at(&colliding, 3), Some(&b"v60754"[..]));
        assert_eq!(colliding.by_name(b"A"), Ok(None));
    }

    #[test]
    fn indexed_variants_find_every_one_of_256_indexes() {
        let mut bytes = [0_u8; 1024];
        let mut records = [[0_u8; VARIANT_RECORD_BYTES]; 256];
        let (chunks, _) = bytes.as_chunks_mut::<4>();
        for (position, chunk) in chunks.iter_mut().enumerate() {
            let index = u8::try_from(255_usize.checked_sub(position).unwrap()).unwrap();
            *chunk = [0, 0, index, 0];
            let offset = u32::try_from(position.checked_mul(4).unwrap()).unwrap();
            records[usize::from(index)] = record(offset, index, b"");
        }
        let all = indexed(&bytes, &bytes, 256, &records);
        for index in 0..=u8::MAX {
            assert_eq!(all.by_index(index).unwrap().unwrap().index, index);
        }
    }

    #[test]
    fn variant_decoding_rejects_duplicate_tags_while_recording_positions() {
        let encoded = [8_u8, 0, 0, 9, 0, 0, 0, 9, 0];
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 2];
        let mut names = NameScratch::new(&encoded, &mut refs);
        let mut records = [[0_u8; VARIANT_RECORD_BYTES]; 2];
        let indexing = VariantIndexing { names: &mut names, records: &mut records };
        assert_eq!(decode_variants(&encoded, 0, Some(indexing)), Err(ViewError::Malformed));
    }

    #[test]
    fn variant_records_are_written_in_tag_order_at_their_wire_positions() {
        let encoded = [12_u8, 4, b'c', 0, 200, 0, 4, b'a', 0, 3, 0, 4, b'b', 0, 40, 0];
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 3];
        let mut names = NameScratch::new(&encoded, &mut refs);
        let mut records = [[0_u8; VARIANT_RECORD_BYTES]; 3];
        let indexing = VariantIndexing { names: &mut names, records: &mut records };
        let (decoded, rest) = decode_variants(&encoded, 0, Some(indexing)).unwrap();
        assert_eq!(rest, &[]);
        assert_eq!(decoded.variants().len(), 3);
        let expected = [(3_u8, 6_u32), (40, 11), (200, 1)];
        // reason: the three arrays hold one entry per variant.
        for ((&wire, (index, offset)), name) in records.iter().zip(expected).zip([b"a", b"b", b"c"])
        {
            let record = VariantRecord::from_wire(wire);
            assert_eq!(record.index(), index);
            assert_eq!(record.byte_offset, offset);
            assert_eq!(record.tag_hash >> RECORD_HASH_SHIFT, name::hash(name) & 0x00FF_FFFF);
        }
        let mut short = [[0_u8; VARIANT_RECORD_BYTES]; 2];
        let short_indexing = VariantIndexing { names: &mut names, records: &mut short };
        assert_eq!(decode_variants(&encoded, 0, Some(short_indexing)), Err(ViewError::Malformed));
    }

    #[test]
    fn variants_are_found_by_name_and_by_index() {
        let encoded = [8_u8, 4, b'a', 0, 3, 0, 4, b'b', 0, 9, 0];
        let (decoded, _) = decode_variants(&encoded, 0, None).unwrap();
        let variants = Variants::Wire(decoded.variants());
        assert_eq!(variants.by_name(b"b").unwrap().unwrap().index, 9);
        assert_eq!(variants.by_index(3).unwrap().unwrap().name, b"a");
        assert_eq!(variants.by_index(4), Ok(None));
        assert_eq!(variants.by_name(b"c"), Ok(None));
        assert_eq!((decoded.maximum_field_count(), decoded.field_count()), (0, 0));
    }

    #[test]
    fn every_one_of_the_256_indexes_may_appear_once() {
        let mut indexes = [0_u32; INDEX_WORDS];
        for index in 0..=u8::MAX {
            assert_eq!(mark_index(index, &mut indexes), Ok(()));
        }
        assert_eq!(mark_index(u8::MAX, &mut indexes), Err(ViewError::Malformed));
        assert_eq!(rank_of(&indexes, u8::MAX), 255);
    }
}
