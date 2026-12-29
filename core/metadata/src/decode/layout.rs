//! The split of the caller workspace into the tables of a decoded metadata.
//!
//! The tables follow each other from the first word-aligned byte, in the order and at the sizes
//! the first pass counted. The name scratch of the second pass and the dense extrinsic-type
//! table share the words after the type offsets: the scratch is done before the table is written.

use core::mem;

use crate::decode::census::{self, WorkspaceCounts};
use crate::decode::resolve::TypeTables;
use crate::decode::{DecodeError, OpenError, table};
use crate::registry::wire::ViewError;
use crate::registry::{self, name, variant};

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The workspace, split into its tables.
#[derive(Debug)]
pub(crate) struct Layout<'work> {
    /// Where each type sits in the metadata, by type id.
    pub type_offsets: &'work mut [[u8; table::TYPE_OFFSET_BYTES]],
    /// The name scratch, then the dense extrinsic-type table.
    pub shared: &'work mut [[u8; table::WORD_BYTES]],
    /// The summary of each type, by type id.
    pub summaries: &'work mut [[u8; table::TYPE_SUMMARY_BYTES]],
    /// The fields and items of every composite and tuple.
    pub children: &'work mut [[u8; table::TYPE_CHILD_BYTES]],
    /// One record per variant, each enum's in index order.
    pub variant_records: &'work mut [[u8; variant::VARIANT_RECORD_BYTES]],
    /// The offset of each transaction extension, in the order the extrinsic encodes them.
    pub extension_offsets: &'work mut [[u8; table::EXTENSION_OFFSET_BYTES]],
    /// One record per pallet.
    pub pallets: &'work mut [[u8; table::DIRECTORY_PALLET_BYTES]],
    /// The name offset of each storage entry, each pallet's sorted by hash.
    pub storage: &'work mut [[u8; table::NAME_OFFSET_BYTES]],
    /// The field types of every variant.
    pub variant_children: &'work mut [[u8; registry::TYPE_ID_BYTES]],
    /// One row per zero-size candidate: its static depth, then two bit sets over the types.
    pub zero_reachability: &'work mut [u8],
    /// Number of names the scratch holds.
    pub names: usize,
}

impl<'work> Layout<'work> {
    /// Splits `workspace` into the tables `counts` sizes.
    pub(crate) fn split(
        workspace: &'work mut [u8],
        counts: &WorkspaceCounts,
    ) -> Result<Self, OpenError> {
        let offset = workspace.as_ptr().align_offset(table::WORD_BYTES);
        let Some(aligned) = workspace.get_mut(offset..) else {
            return Err(OpenError::InsufficientWorkspace);
        };
        let shared_words = census::shared_words(counts).map_err(OpenError::MalformedMetadata)?;
        let zero_bytes = counts
            .zero_rows
            .checked_mul(census::zero_row_bytes(counts.type_count))
            .ok_or(OpenError::MalformedMetadata(DecodeError::Malformed))?;
        let mut remaining = Unallocated(aligned);
        Ok(Self {
            type_offsets: remaining.take(counts.type_count)?,
            shared: remaining.take(shared_words)?,
            summaries: remaining.take(counts.type_count)?,
            children: remaining.take(counts.type_children)?,
            variant_records: remaining.take(counts.variants)?,
            extension_offsets: remaining.take(counts.extensions)?,
            pallets: remaining.take(counts.pallets)?,
            storage: remaining.take(counts.storage)?,
            variant_children: remaining.take(counts.variant_children)?,
            zero_reachability: remaining.take::<1>(zero_bytes)?.as_flattened_mut(),
            names: counts.names,
        })
    }

    /// Returns the tables apart, with the first `active` extension offsets: those the analysis
    /// after the fill only reads, and those it writes.
    pub(crate) fn parts(
        self,
        bytes: &'work [u8],
        active: usize,
    ) -> Result<Parts<'work>, ViewError> {
        let Ok(type_count) = u32::try_from(self.type_offsets.len()) else {
            return Err(ViewError::Malformed);
        };
        let dense_len = self.type_offsets.len();
        let Some(dense) = self.shared.get_mut(..dense_len) else {
            return Err(ViewError::Malformed);
        };
        let Some(extension_offsets) = self.extension_offsets.get(..active) else {
            return Err(ViewError::Malformed);
        };
        let settled = Settled {
            bytes,
            type_count,
            type_offsets: self.type_offsets,
            children: self.children,
            variant_records: self.variant_records,
            variant_children: self.variant_children,
            extension_offsets,
        };
        Ok(Parts {
            settled,
            summaries: self.summaries,
            dense,
            zero_reachability: self.zero_reachability,
        })
    }
}

/// The tables the analysis after the fill only reads.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Settled<'parts> {
    /// The whole metadata.
    pub bytes: &'parts [u8],
    /// Number of types in the registry.
    pub type_count: u32,
    /// Where each type sits in the metadata, by type id.
    pub type_offsets: &'parts [[u8; table::TYPE_OFFSET_BYTES]],
    /// The fields and items of every composite and tuple.
    pub children: &'parts [[u8; table::TYPE_CHILD_BYTES]],
    /// One record per variant, each enum's in index order.
    pub variant_records: &'parts [[u8; variant::VARIANT_RECORD_BYTES]],
    /// The field types of every variant.
    pub variant_children: &'parts [[u8; registry::TYPE_ID_BYTES]],
    /// The offset of each transaction extension the extrinsic encodes.
    pub extension_offsets: &'parts [[u8; table::EXTENSION_OFFSET_BYTES]],
}

impl<'parts> Settled<'parts> {
    /// Returns the type tables, with `summaries` as they stand.
    pub(crate) const fn types<'tables>(
        &self,
        summaries: &'tables [[u8; table::TYPE_SUMMARY_BYTES]],
    ) -> TypeTables<'tables>
    where
        'parts: 'tables,
    {
        TypeTables {
            bytes: self.bytes,
            type_count: self.type_count,
            type_offsets: self.type_offsets,
            summaries,
            children: self.children,
            variant_records: self.variant_records,
            variant_children: self.variant_children,
        }
    }
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The tables apart, returned by [`Layout::parts`].
#[derive(Debug)]
pub(crate) struct Parts<'parts> {
    /// The tables the analysis only reads.
    pub settled: Settled<'parts>,
    /// The summary of each type, by type id.
    pub summaries: &'parts mut [[u8; table::TYPE_SUMMARY_BYTES]],
    /// The dense extrinsic-type table, the analysis's work words until it is written.
    pub dense: &'parts mut [[u8; table::WORD_BYTES]],
    /// One row per zero-size candidate.
    pub zero_reachability: &'parts mut [u8],
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The part of the workspace no table has taken yet.
#[derive(Debug)]
struct Unallocated<'work>(&'work mut [u8]);

impl<'work> Unallocated<'work> {
    /// Takes `count` records of `N` bytes off the front.
    fn take<const N: usize>(&mut self, count: usize) -> Result<&'work mut [[u8; N]], OpenError> {
        let len = count.checked_mul(N).ok_or(OpenError::InsufficientWorkspace)?;
        let Some((table, rest)) = mem::take(&mut self.0).split_at_mut_checked(len) else {
            return Err(OpenError::InsufficientWorkspace);
        };
        self.0 = rest;
        Ok(table.as_chunks_mut().0)
    }
}

/// Returns the name scratch: the first `count` name records of the shared words.
pub(crate) fn names(
    shared: &mut [[u8; table::WORD_BYTES]],
    count: usize,
) -> &mut [[u8; name::NAME_REF_BYTES]] {
    let records = shared.as_flattened_mut().as_chunks_mut().0;
    let len = count.min(records.len());
    records.get_mut(..len).unwrap_or(&mut [])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_returns_empty_tables_at_their_construction_position() {
        let mut words = [[0_u8; table::WORD_BYTES]; 4];
        let start = words.as_ptr().addr();
        let mut remaining = Unallocated(words.as_flattened_mut());
        let empty = remaining.take::<{ table::WORD_BYTES }>(0).unwrap();
        assert_eq!(empty.as_ptr().addr(), start);
        let full = remaining.take::<{ table::WORD_BYTES }>(4).unwrap();
        assert_eq!(full.as_ptr().addr(), start);
        let last = remaining.take::<{ table::DIRECTORY_PALLET_BYTES }>(0).unwrap();
        assert_eq!(last.as_ptr().addr(), start.checked_add(16).unwrap());
        assert_eq!(remaining.0.len(), 0);
        assert_eq!(
            remaining.take::<{ table::WORD_BYTES }>(1),
            Err(OpenError::InsufficientWorkspace)
        );
    }
}
