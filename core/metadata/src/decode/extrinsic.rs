//! Extrinsic metadata: the supported versions, the address, call and signature types, and the
//! transaction extensions with their order for each extension version.

use crate::cast;
use crate::decode::header::Version;
use crate::decode::open::{Metadata, MetadataView};
use crate::decode::{self, DecodeError};
use crate::registry::TypeId;
use crate::registry::sequence::{Counted, Element};
use crate::registry::wire::{self, ViewError};

/// Most supported extrinsic versions: one per byte value.
pub const MAX_SUPPORTED_VERSIONS: u32 = 1 << u8::BITS;

/// Bits of one word of the set of versions seen.
const SEEN_WORD_BITS: u8 = cast::truncate_u32_to_u8(u32::BITS);

/// Words of the set of versions seen: one bit for each byte value.
const SEEN_WORDS: usize = wire::BYTE_VALUES / cast::widen_u32_to_usize(u32::BITS);

/// The fixed part of extrinsic metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtrinsicHeader<'bytes> {
    /// The extrinsic versions the runtime accepts; V15 records one.
    pub supported_versions: &'bytes [u8],
    /// Type of the address of a signed extrinsic.
    pub address_ty: TypeId,
    /// Type of the call.
    pub call_ty: TypeId,
    /// Type of the signature of a signed extrinsic.
    pub signature_ty: TypeId,
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// Extrinsic metadata with its transaction extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtrinsicMetadata<'bytes> {
    /// The fixed part.
    pub header: ExtrinsicHeader<'bytes>,
    /// Every transaction extension, in declaration order.
    pub extensions: Counted<'bytes, TransactionExtension<'bytes>>,
    /// The order in which a signed extrinsic carries the extensions.
    pub extension_order: ExtensionOrder<'bytes>,
}

impl ExtrinsicMetadata<'_> {
    /// Returns the number of extensions a signed extrinsic of version 4 carries, or `None` when
    /// the metadata names none for it.
    #[must_use]
    pub const fn extension_count(&self) -> Option<u32> {
        match self.extension_order {
            ExtensionOrder::Declaration => Some(self.extensions.len()),
            ExtensionOrder::Indexed(versions) => match versions.active_indexes {
                Some(indexes) => Some(indexes.count),
                None => None,
            },
        }
    }
}

/// The order in which a signed extrinsic carries the transaction extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionOrder<'bytes> {
    /// Every extension in declaration order: V15.
    Declaration,
    /// The order each extension version lists: V16.
    Indexed(ExtensionVersions<'bytes>),
}

/// The extensions each extension version lists, by index into the declared extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionVersions<'bytes> {
    /// Number of extension versions.
    pub count: u32,
    /// The versions and their indexes.
    pub bytes: &'bytes [u8],
    /// The indexes of extension version 0, which signed extrinsics of version 4 use.
    pub active_indexes: Option<CompactIndexes<'bytes>>,
}

/// A sequence of compact indexes, read in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactIndexes<'bytes> {
    /// Number of indexes.
    pub count: u32,
    /// The indexes.
    pub bytes: &'bytes [u8],
}

impl<'bytes> CompactIndexes<'bytes> {
    /// Returns an iterator over the indexes.
    #[must_use]
    pub const fn iter(self) -> CompactIndexIter<'bytes> {
        CompactIndexIter { remaining: self.count, bytes: self.bytes }
    }
}

/// Iterator over [`CompactIndexes`], returned by [`CompactIndexes::iter`].
#[derive(Debug, Clone)]
pub struct CompactIndexIter<'bytes> {
    /// Indexes not yet read.
    remaining: u32,
    /// Their bytes.
    bytes: &'bytes [u8],
}

impl Iterator for CompactIndexIter<'_> {
    type Item = Result<u32, ViewError>;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn next(&mut self) -> Option<Self::Item> {
        let after = self.remaining.checked_sub(1)?;
        let (index, rest) = match wire::compact_u32(self.bytes) {
            Ok(read) => read,
            Err(failure) => return Some(Err(failure)),
        };
        self.bytes = rest;
        self.remaining = after;
        Some(Ok(index))
    }
}

/// One transaction extension: its identifier, its explicit type and its implicit type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionExtension<'bytes> {
    /// Identifier of the extension.
    pub identifier: &'bytes [u8],
    /// Type of the data the extrinsic carries.
    pub ty: TypeId,
    /// Type of the data the signature covers beside it.
    pub implicit: TypeId,
}

impl<'bytes> Element<'bytes> for TransactionExtension<'bytes> {
    type Context = u32;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: u32) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (identifier, rest) = wire::text(input).map_err(decode::malformed)?;
        let (ty, rest) = wire::type_id(rest, context).map_err(decode::malformed)?;
        let (implicit, rest) = wire::type_id(rest, context).map_err(decode::malformed)?;
        Ok((TransactionExtension { identifier, ty, implicit }, rest))
    }
}

/// Cursor over the transaction extensions a signed v4 extrinsic encodes, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionExtensionCursor {
    /// Position of the next extension among the extension offsets.
    active_offset: u32,
    /// Extensions not yet read.
    active_remaining: u32,
}

impl TransactionExtensionCursor {
    /// Returns a cursor over the first `count` extensions.
    pub(crate) const fn new(count: u32) -> Self {
        Self { active_offset: 0, active_remaining: count }
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the next extension of `metadata`.
    pub fn next<'metadata>(
        &mut self,
        metadata: &Metadata<'metadata>,
    ) -> Result<Option<TransactionExtension<'metadata>>, ViewError> {
        self.next_in_view(&metadata.view())
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the next extension of `metadata` without rebuilding an owned [`Metadata`].
    pub fn next_in_view<'metadata>(
        &mut self,
        metadata: &MetadataView<'metadata, '_>,
    ) -> Result<Option<TransactionExtension<'metadata>>, ViewError> {
        let offsets = metadata.extension_offsets();
        let start = cast::widen_u32_to_usize(self.active_offset);
        let end = start.saturating_add(cast::widen_u32_to_usize(self.active_remaining));
        if start > offsets.len() || end > offsets.len() {
            return Err(ViewError::Malformed);
        }
        let Some(after) = self.active_remaining.checked_sub(1) else { return Ok(None) };
        let Some(&offset) = offsets.get(start) else { return Err(ViewError::Malformed) };
        let offset = cast::widen_u32_to_usize(u32::from_le_bytes(offset));
        let Some(input) = metadata.bytes().get(offset..) else { return Err(ViewError::Malformed) };
        let Ok((extension, _)) = TransactionExtension::decode(input, metadata.type_count()) else {
            return Err(ViewError::Malformed);
        };
        self.active_offset = self.active_offset.saturating_add(1);
        self.active_remaining = after;
        Ok(Some(extension))
    }

    /// Returns this cursor narrowed to the extension `index` places past its next one, which
    /// [`Self::next`] then reads; past its last extension, the cursor reads none.
    #[must_use]
    pub const fn at(self, index: u32) -> Self {
        if index < self.active_remaining {
            Self { active_offset: self.active_offset.saturating_add(index), active_remaining: 1 }
        } else {
            Self {
                active_offset: self.active_offset.saturating_add(self.active_remaining),
                active_remaining: 0,
            }
        }
    }
}

/// Decodes the fixed part of extrinsic metadata.
pub(crate) fn decode_header(
    input: &[u8],
    type_count: u32,
    version: Version,
) -> Result<(ExtrinsicHeader<'_>, &[u8]), DecodeError> {
    let (supported_versions, rest) = match version {
        Version::V15 => wire::take(input, 1).map_err(decode::malformed)?,
        Version::V16 => decode_supported_versions(input)?,
    };
    let (address_ty, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    let (call_ty, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    let (signature_ty, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    Ok((ExtrinsicHeader { supported_versions, address_ty, call_ty, signature_ty }, rest))
}

/// Decodes extrinsic metadata.
pub(crate) fn decode(
    input: &[u8],
    type_count: u32,
    version: Version,
) -> Result<(ExtrinsicMetadata<'_>, &[u8]), DecodeError> {
    let (header, rest) = decode_header(input, type_count, version)?;
    let (extension_order, rest) = match version {
        Version::V15 => {
            let (_, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
            (ExtensionOrder::Declaration, rest)
        }
        Version::V16 => {
            let (versions, rest) = decode_extension_versions(rest)?;
            (ExtensionOrder::Indexed(versions), rest)
        }
    };
    let (extensions, rest) = Counted::decode(rest, type_count)?;
    Ok((ExtrinsicMetadata { header, extensions, extension_order }, rest))
}

/// Decodes the supported extrinsic versions of V16: a nonempty list of distinct bytes.
pub(crate) fn decode_supported_versions(input: &[u8]) -> Result<(&[u8], &[u8]), DecodeError> {
    let (count, rest) = wire::length(input).map_err(decode::malformed)?;
    if count == 0 || count > MAX_SUPPORTED_VERSIONS {
        return Err(DecodeError::Malformed);
    }
    let (versions, rest) =
        wire::take(rest, cast::widen_u32_to_usize(count)).map_err(decode::malformed)?;
    let mut seen = [0_u32; SEEN_WORDS];
    for &version in versions {
        let Some(word) = seen.get_mut(usize::from(version / SEEN_WORD_BITS)) else {
            return Err(DecodeError::Malformed);
        };
        // reason: the remainder is below the word's width, so the shift never wraps.
        let bit = 1_u32.wrapping_shl(u32::from(version % SEEN_WORD_BITS));
        if *word & bit != 0 {
            return Err(DecodeError::Malformed);
        }
        *word |= bit;
    }
    Ok((versions, rest))
}

/// Decodes a sequence of compact indexes.
pub(crate) fn decode_compact_indexes(
    input: &[u8],
) -> Result<(CompactIndexes<'_>, &[u8]), DecodeError> {
    let (count, start) = wire::length(input).map_err(decode::malformed)?;
    let mut rest = start;
    for _ in 0..count {
        (_, rest) = wire::compact_u32(rest).map_err(decode::malformed)?;
    }
    let bytes = start.get(..wire::consumed(start, rest)).unwrap_or(&[]);
    Ok((CompactIndexes { count, bytes }, rest))
}

/// Decodes the extension versions of V16: strictly ascending versions, each with its indexes.
pub(crate) fn decode_extension_versions(
    input: &[u8],
) -> Result<(ExtensionVersions<'_>, &[u8]), DecodeError> {
    let (count, start) = wire::length(input).map_err(decode::malformed)?;
    let mut rest = start;
    let mut previous: Option<u8> = None;
    let mut active_indexes = None;
    for _ in 0..count {
        let (version, after) = wire::byte(rest).map_err(decode::malformed)?;
        if previous.is_some_and(|prior| version <= prior) {
            return Err(DecodeError::Malformed);
        }
        previous = Some(version);
        let (indexes, after) = decode_compact_indexes(after)?;
        rest = after;
        if version == 0 {
            active_indexes = Some(indexes);
        }
    }
    let bytes = start.get(..wire::consumed(start, rest)).unwrap_or(&[]);
    Ok((ExtensionVersions { count, bytes, active_indexes }, rest))
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::compact;

    use super::*;
    use crate::decode::{ExtensionsError, census};

    fn identifiers(extrinsic: &ExtrinsicMetadata<'_>) -> [&'static str; 2] {
        let mut names = ["", ""];
        // reason: every fixture of these tests declares two extensions.
        for (slot, extension) in names.iter_mut().zip(extrinsic.extensions.iter()) {
            *slot = match extension.unwrap().identifier {
                b"A" => "A",
                b"B" => "B",
                _ => "?",
            };
        }
        names
    }

    #[test]
    fn v15_extrinsic_metadata_borrows_its_version_and_ordered_extensions() {
        let encoded = [4_u8, 0, 4, 8, 12, 8, 4, b'A', 4, 0, 4, b'B', 8, 0];
        let (extrinsic, rest) = decode(&encoded, 4, Version::V15).unwrap();
        assert_eq!(rest, &[]);
        assert_eq!(extrinsic.header.supported_versions, &[4]);
        assert_eq!(extrinsic.header.supported_versions.as_ptr(), encoded.as_ptr());
        assert_eq!(extrinsic.extensions.len(), 2);
        assert_eq!(extrinsic.extension_count(), Some(2));
        assert_eq!(identifiers(&extrinsic), ["A", "B"]);
        for length in 0..encoded.len() {
            assert_eq!(decode(&encoded[..length], 4, Version::V15), Err(DecodeError::Malformed));
        }
        let mut invalid_extra = encoded;
        invalid_extra[4] = 16;
        assert_eq!(decode(&invalid_extra, 4, Version::V15), Err(DecodeError::Malformed));
    }

    #[test]
    fn v16_extrinsic_metadata_follows_authenticated_extension_indexes() {
        let encoded = [4_u8, 4, 0, 4, 8, 4, 0, 8, 4, 0, 8, 4, b'A', 4, 0, 4, b'B', 8, 0];
        let (extrinsic, rest) = decode(&encoded, 4, Version::V16).unwrap();
        assert_eq!(rest, &[]);
        assert_eq!(extrinsic.header.supported_versions, &[4]);
        assert_eq!(extrinsic.extension_count(), Some(2));
        let ExtensionOrder::Indexed(versions) = extrinsic.extension_order else { panic!() };
        let indexes: [Option<Result<u32, ViewError>>; 3] = {
            let mut iter = versions.active_indexes.unwrap().iter();
            [iter.next(), iter.next(), iter.next()]
        };
        assert_eq!(indexes, [Some(Ok(1)), Some(Ok(0)), None]);
        assert_eq!(identifiers(&extrinsic), ["A", "B"]);
    }

    #[test]
    fn transaction_extension_versions_select_version_zero_for_signed_v4() {
        for encoded in [&[4_u8, 0, 4, 0][..], &[8, 0, 4, 0, 2, 4, 4]] {
            let (versions, rest) = decode_extension_versions(encoded).unwrap();
            assert_eq!(rest, &[]);
            assert_eq!(versions.count, u32::from(encoded[0] / 4));
            let mut indexes = versions.active_indexes.unwrap().iter();
            assert_eq!(indexes.next(), Some(Ok(0)));
            assert_eq!(indexes.next(), None);
        }
    }

    #[test]
    fn transaction_extension_versions_reject_duplicate_and_unsorted_maps() {
        for encoded in [[8_u8, 1, 0, 1, 0], [8, 2, 0, 1, 0]] {
            assert_eq!(decode_extension_versions(&encoded), Err(DecodeError::Malformed));
        }
    }

    #[test]
    fn transaction_extension_versions_admit_maps_without_signed_v4_extensions() {
        for encoded in [&[0_u8][..], &[4, 1, 4, 0]] {
            let (versions, rest) = decode_extension_versions(encoded).unwrap();
            assert!(versions.active_indexes.is_none());
            assert_eq!(rest, &[]);
        }
    }

    #[test]
    fn supported_extrinsic_versions_require_a_unique_nonempty_list() {
        assert_eq!(decode_supported_versions(&[8, 4, 5]), Ok((&[4_u8, 5][..], &[][..])));
        for encoded in [&[0_u8][..], &[8, 4, 4]] {
            assert_eq!(decode_supported_versions(encoded), Err(DecodeError::Malformed));
        }
    }

    #[test]
    fn supported_extrinsic_versions_hold_at_most_one_of_each_byte() {
        let mut encoded = [0_u8; 259];
        encoded[0] = 0x01;
        encoded[1] = 0x04;
        // reason: the 256 slots after the length hold one version each.
        for (slot, version) in encoded[2..258].iter_mut().zip(0..=u8::MAX) {
            *slot = version;
        }
        let (versions, rest) = decode_supported_versions(&encoded[..258]).unwrap();
        assert_eq!(versions.len(), 256);
        assert_eq!(rest, &[]);
        encoded[0] = 0x05;
        assert_eq!(decode_supported_versions(&encoded), Err(DecodeError::Malformed));
    }

    fn pinned_workspace() -> Vec<u8> {
        let size = census::workspace_len(subtensor_metadata::METADATA).unwrap();
        alloc::vec![0_u8; size]
    }

    #[test]
    fn transaction_extension_cursors_bound_their_active_window() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let initial = metadata.transaction_extension_cursor().unwrap();
        let length = u32::try_from(metadata.view().extension_offsets().len()).unwrap();
        assert!(length > 1);
        assert_eq!(initial.active_remaining, length);
        let mut complete = initial;
        for start in 0..=length {
            let mut empty =
                TransactionExtensionCursor { active_offset: start, active_remaining: 0 };
            assert_eq!(empty.next(&metadata), Ok(None));
            if start == length {
                break;
            }
            let expected = complete.next(&metadata).unwrap().unwrap();
            let mut selected =
                TransactionExtensionCursor { active_offset: start, active_remaining: 1 };
            assert_eq!(selected.next(&metadata), Ok(Some(expected)));
            assert_eq!(selected.active_offset, start.checked_add(1).unwrap());
            assert_eq!(selected.active_remaining, 0);
            assert_eq!(selected.next(&metadata), Ok(None));
        }
        assert_eq!(complete.next(&metadata), Ok(None));
        let past = length.checked_add(1).unwrap();
        let invalid = [(0, past), (0, u32::MAX), (length, 1), (past, 0), (u32::MAX, 0)];
        for (active_offset, active_remaining) in invalid {
            let mut cursor = TransactionExtensionCursor { active_offset, active_remaining };
            let before = cursor;
            assert_eq!(cursor.next(&metadata), Err(ViewError::Malformed));
            assert_eq!(cursor, before);
        }
        for out_of_range in [length, length.saturating_add(5), u32::MAX] {
            let mut past_end = initial.at(out_of_range);
            assert_eq!(past_end.active_offset, length);
            assert_eq!(past_end.active_remaining, 0);
            assert_eq!(past_end.next(&metadata), Ok(None));
        }
    }

    #[test]
    fn metadata_without_extension_version_zero_still_answers_generic_queries() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let ExtensionOrder::Indexed(versions) = metadata.extrinsic().unwrap().extension_order
        else {
            panic!("pinned metadata is V16");
        };
        assert_eq!(versions.bytes.first(), Some(&0));
        let at = wire::offset_in(subtensor_metadata::METADATA, versions.bytes).unwrap();
        let mut altered = Vec::from(subtensor_metadata::METADATA);
        altered[at] = 1;
        let mut altered_work = pinned_workspace();
        let source = Metadata::init(&altered, &mut altered_work).unwrap();
        assert_eq!(source.spec_name(), b"node-subtensor");
        assert_eq!(
            source.transaction_extension_cursor(),
            Err(ExtensionsError::UnsupportedExtrinsicVersion)
        );
        assert_eq!(source.extrinsic().unwrap().extension_count(), None);
        let mut invalid = TransactionExtensionCursor::new(1);
        assert_eq!(invalid.next(&source), Err(ViewError::Malformed));
        assert_eq!(invalid, TransactionExtensionCursor::new(1));
    }

    /// Returns the pinned metadata with its active extension list cut to its first `count`
    /// indexes.
    fn with_active_indexes(indexes: &CompactIndexes<'_>, count: u32) -> Vec<u8> {
        let pinned = subtensor_metadata::METADATA;
        let index_start = wire::offset_in(pinned, indexes.bytes).unwrap();
        let count_len = compact::byte_len(u128::from(indexes.count));
        let mut rest = indexes.bytes;
        for _ in 0..count {
            rest = compact::decode::<u32>(rest).unwrap().1;
        }
        let kept_len = indexes.bytes.len().checked_sub(rest.len()).unwrap();
        let mut altered = Vec::from(&pinned[..index_start.checked_sub(count_len).unwrap()]);
        let mut prefix = [0_u8; 5];
        let prefix_len = compact::encode_into(u128::from(count), &mut prefix).unwrap();
        altered.extend_from_slice(&prefix[..prefix_len]);
        altered.extend_from_slice(&indexes.bytes[..kept_len]);
        let index_end = index_start.checked_add(indexes.bytes.len()).unwrap();
        altered.extend_from_slice(&pinned[index_end..]);
        altered
    }

    #[test]
    fn a_shorter_active_extension_list_bounds_the_cursor() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let ExtensionOrder::Indexed(versions) = metadata.extrinsic().unwrap().extension_order
        else {
            panic!("pinned metadata is V16");
        };
        let indexes = versions.active_indexes.unwrap();
        for count in [0, indexes.count.checked_sub(1).unwrap()] {
            let altered = with_active_indexes(&indexes, count);
            let mut altered_work = alloc::vec![0_u8; census::workspace_len(&altered).unwrap()];
            let active = Metadata::init(&altered, &mut altered_work).unwrap();
            let mut selected = active.transaction_extension_cursor().unwrap();
            for _ in 0..count {
                assert!(selected.next(&active).unwrap().is_some());
            }
            assert_eq!(selected.next(&active), Ok(None));
            let mut forged =
                TransactionExtensionCursor { active_offset: count, active_remaining: 1 };
            let before = forged;
            assert_eq!(forged.next(&active), Err(ViewError::Malformed));
            assert_eq!(forged, before);
        }
    }
}
