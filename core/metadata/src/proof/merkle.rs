//! The RFC-0078 type information tree and the metadata digest.
//!
//! Each type or enum variant an extrinsic reaches is one leaf, hashed with BLAKE3. The tree of
//! `n` leaves is a complete binary tree of `2n - 1` nodes in an array, the leaves last; the parent
//! of node `i` is node `(i - 1) / 2`.

use core::num::NonZeroU64;

use crypto::hash;
use scale::compact;
use scale::output::EncodeError;

use crate::cast;
use crate::decode::open::Metadata;
use crate::proof::GenerateError;
use crate::proof::leaf::{self, LeafDef, Sink};
use crate::proof::wire::{self, DigestFields};
use crate::registry::path::Path;
use crate::registry::sequence::CountedIter;
use crate::registry::variant::{IndexedVariants, Variant, Variants};
use crate::registry::{TypeDef, TypeId, TypeKind};
use crate::value::walk::HitSet;

/// Version byte of the metadata digest.
const DIGEST_VERSION: u8 = 1;

/// Stack buffer size for one-shot hashing of typical chain facts in [`digest_from_info`].
const DIGEST_STACK_BYTES: usize = 256;

/// Bytes of the bit set of one enum's variant indexes.
const INDEX_SET_BYTES: usize = 32;

/// Number of variant indexes.
const VARIANT_INDEXES: u16 = 256;

/// Bits of a byte of the index bit set.
const BITS_PER_BYTE: u8 = 8;

/// Children of a tree node.
const BRANCHING: u32 = 2;

/// Nodes of a sibling pair.
const PAIR: usize = 2;

/// The two hashes the metadata digest commits to besides the chain facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigestInput {
    /// Root of the type information tree.
    pub type_information_tree_root: [u8; wire::NODE_BYTES],
    /// BLAKE3 of the encoded extrinsic metadata.
    pub extrinsic_metadata_hash: [u8; wire::NODE_BYTES],
}

/// The sizes generating the tree of a metadata needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeMeasurement {
    /// Number of leaves.
    pub leaf_count: usize,
    /// Bytes of the longest leaf or the extrinsic metadata.
    pub temporary: usize,
    /// Bytes of scratch: the temporary bytes and the tree.
    pub scratch: usize,
}

/// A tree written into scratch and its roots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltTree<'scratch> {
    /// Every node.
    pub nodes: &'scratch [[u8; wire::NODE_BYTES]],
    /// The roots.
    pub roots: DigestInput,
}

/// One leaf of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MerkleLeaf<'bytes> {
    /// The type.
    pub type_id: TypeId,
    /// Path of the type.
    pub path: Path<'bytes>,
    /// What the leaf holds.
    pub type_def: LeafDef<'bytes>,
    /// Rank of the type among the types an extrinsic reaches.
    pub dense_id: u32,
    /// Index of the variant, for an enum leaf.
    pub variant_index: Option<u8>,
}

/// How a pending enum visits its variants in ascending index order.
#[derive(Debug, Clone)]
enum PendingOrder<'bytes> {
    /// Indexed variants are already sorted by index in the workspace table.
    Indexed {
        /// Indexed variant table.
        variants: IndexedVariants<'bytes>,
        /// Next record position to emit.
        position: usize,
        /// Previous emitted variant index, verifying strict ascending order.
        previous: Option<u8>,
    },
    /// Wire variants already appear in strictly ascending index order.
    Ascending(CountedIter<'bytes, Variant<'bytes>>),
    /// Unsorted wire variants visited in ascending index order via a bit set.
    Scanned {
        /// The enum's variants.
        variants: Variants<'bytes>,
        /// Bit set of its variant indexes.
        indexes: [u8; INDEX_SET_BYTES],
        /// Next index to probe.
        search: u16,
    },
}

/// The enum whose variants a cursor is visiting.
#[derive(Debug, Clone)]
struct PendingEnum<'bytes> {
    /// The enum type.
    type_id: TypeId,
    /// Its path.
    path: Path<'bytes>,
    /// Its rank.
    dense_id: u32,
    /// Its ordered variant traversal state.
    order: PendingOrder<'bytes>,
}

impl<'bytes> PendingEnum<'bytes> {
    /// The enum `type_id`, before its first variant.
    fn try_new(
        type_id: TypeId,
        path: &Path<'bytes>,
        dense_id: u32,
        variants: &Variants<'bytes>,
    ) -> Result<Self, GenerateError> {
        if variants.is_empty() {
            return Err(GenerateError::Malformed);
        }
        let order = match *variants {
            Variants::Indexed(indexed) => {
                PendingOrder::Indexed { variants: indexed, position: 0, previous: None }
            }
            Variants::Wire(wire) => {
                let (indexes, ascending) = index_variants(variants)?;
                if ascending {
                    PendingOrder::Ascending(wire.iter())
                } else {
                    PendingOrder::Scanned { variants: *variants, indexes, search: 0 }
                }
            }
            Variants::Proof(_) => {
                let (indexes, _) = index_variants(variants)?;
                PendingOrder::Scanned { variants: *variants, indexes, search: 0 }
            }
        };
        Ok(Self { type_id, path: *path, dense_id, order })
    }
}

/// Cursor over the leaves of a metadata, in tree order: by type, then by variant index.
#[derive(Debug, Clone)]
pub struct LeafCursor<'metadata, 'bytes> {
    /// The metadata.
    metadata: &'metadata Metadata<'bytes>,
    /// The next type to look at.
    type_index: u32,
    /// The rank the next reached type gets.
    dense_id: u32,
    /// The enum whose variants are being visited.
    pending: Option<PendingEnum<'bytes>>,
}

impl<'metadata, 'bytes> LeafCursor<'metadata, 'bytes> {
    /// A cursor over the leaves of `metadata`.
    pub const fn new(metadata: &'metadata Metadata<'bytes>) -> Self {
        Self { metadata, type_index: 0, dense_id: 0, pending: None }
    }

    /// Returns the next leaf.
    pub fn next_leaf(&mut self) -> Result<Option<MerkleLeaf<'bytes>>, GenerateError> {
        // Bound: each pass emits one variant or advances `type_index` up to `type_count()`.
        loop {
            if let Some(found) = self.next_variant()? {
                return Ok(Some(found));
            }
            if self.type_index == self.metadata.type_count() {
                return Ok(None);
            }
            let index = self.type_index;
            self.type_index = index.checked_add(1).ok_or(GenerateError::Overflow)?;
            let type_id = TypeId::new(index);
            let summary = self.metadata.view().summary_of(type_id).map_err(GenerateError::query)?;
            if summary.accessible == 0 {
                continue;
            }
            let path = self.metadata.path(type_id).map_err(GenerateError::query)?;
            let dense_id = self.dense_id;
            self.dense_id = dense_id.checked_add(1).ok_or(GenerateError::Overflow)?;
            let definition =
                self.metadata.resolve_definition(type_id).map_err(GenerateError::query)?;
            let single = match definition {
                TypeDef::Variant(variants) => {
                    self.pending = Some(PendingEnum::try_new(type_id, &path, dense_id, &variants)?);
                    None
                }
                TypeDef::Composite(_)
                | TypeDef::Tuple(_)
                | TypeDef::Sequence(_)
                | TypeDef::Array { len: _, ty: _ }
                | TypeDef::BitSequence(_)
                | TypeDef::Primitive(_)
                | TypeDef::Compact(_) => single_leaf(&definition),
            };
            if let Some(type_def) = single {
                return Ok(Some(MerkleLeaf {
                    type_id,
                    path,
                    type_def,
                    dense_id,
                    variant_index: None,
                }));
            }
        }
    }

    /// Returns the next leaf whose type is mentioned by `hits`, advancing `ordinal` past skipped
    /// types in O(1) without decoding their paths or variants.
    pub(crate) fn next_mentioned_leaf(
        &mut self,
        hits: &HitSet,
        ordinal: &mut usize,
    ) -> Result<Option<(usize, MerkleLeaf<'bytes>)>, GenerateError> {
        // Bound: each pass emits one leaf or advances `type_index` up to `type_count()`.
        loop {
            if let Some(found) = self.next_variant()? {
                let current = *ordinal;
                *ordinal = current.checked_add(1).ok_or(GenerateError::Overflow)?;
                return Ok(Some((current, found)));
            }
            if self.type_index == self.metadata.type_count() {
                return Ok(None);
            }
            let index = self.type_index;
            self.type_index = index.checked_add(1).ok_or(GenerateError::Overflow)?;
            let type_id = TypeId::new(index);
            let summary = self.metadata.view().summary_of(type_id).map_err(GenerateError::query)?;
            if summary.accessible == 0 {
                continue;
            }
            let dense_id = self.dense_id;
            self.dense_id = dense_id.checked_add(1).ok_or(GenerateError::Overflow)?;
            if !hits.mentions_type(type_id) {
                let skipped = skipped_leaf_count(summary.kind, summary.data0)?;
                *ordinal = ordinal.checked_add(skipped).ok_or(GenerateError::Overflow)?;
                continue;
            }
            let path = self.metadata.path(type_id).map_err(GenerateError::query)?;
            let definition =
                self.metadata.resolve_definition(type_id).map_err(GenerateError::query)?;
            let single = match definition {
                TypeDef::Variant(variants) => {
                    self.pending = Some(PendingEnum::try_new(type_id, &path, dense_id, &variants)?);
                    None
                }
                TypeDef::Composite(_)
                | TypeDef::Tuple(_)
                | TypeDef::Sequence(_)
                | TypeDef::Array { len: _, ty: _ }
                | TypeDef::BitSequence(_)
                | TypeDef::Primitive(_)
                | TypeDef::Compact(_) => single_leaf(&definition),
            };
            if let Some(type_def) = single {
                let current = *ordinal;
                *ordinal = current.checked_add(1).ok_or(GenerateError::Overflow)?;
                return Ok(Some((
                    current,
                    MerkleLeaf { type_id, path, type_def, dense_id, variant_index: None },
                )));
            }
        }
    }

    /// Returns the next variant of the pending enum, clearing it once every index is visited.
    fn next_variant(&mut self) -> Result<Option<MerkleLeaf<'bytes>>, GenerateError> {
        let Some(pending) = self.pending.as_mut() else { return Ok(None) };
        let next = match &mut pending.order {
            PendingOrder::Indexed { variants, position, previous } => {
                if *position >= variants.record_count() {
                    None
                } else {
                    let variant = variants.at_position(*position).map_err(GenerateError::view)?;
                    if previous.is_some_and(|prior| variant.index <= prior) {
                        return Err(GenerateError::Malformed);
                    }
                    *previous = Some(variant.index);
                    *position = position.checked_add(1).ok_or(GenerateError::Overflow)?;
                    Some(variant)
                }
            }
            PendingOrder::Ascending(iter) => match iter.next() {
                Some(variant) => Some(variant.map_err(GenerateError::view)?),
                None => None,
            },
            PendingOrder::Scanned { variants, indexes, search } => {
                let mut found = None;
                for candidate in *search..VARIANT_INDEXES {
                    let Ok(index) = u8::try_from(candidate) else {
                        return Err(GenerateError::Overflow);
                    };
                    if !has_index(indexes, index) {
                        continue;
                    }
                    *search = candidate.checked_add(1).ok_or(GenerateError::Overflow)?;
                    let variant = variants
                        .by_index(index)
                        .map_err(GenerateError::view)?
                        .ok_or(GenerateError::Malformed)?;
                    found = Some(variant);
                    break;
                }
                found
            }
        };
        let Some(variant) = next else {
            self.pending = None;
            return Ok(None);
        };
        Ok(Some(MerkleLeaf {
            type_id: pending.type_id,
            path: pending.path,
            type_def: LeafDef::Enumeration(variant),
            dense_id: pending.dense_id,
            variant_index: Some(variant.index),
        }))
    }
}

/// Returns how many Merkle leaves an unmentioned type contributes to the tree.
fn skipped_leaf_count(kind: TypeKind, data0: u32) -> Result<usize, GenerateError> {
    match kind {
        TypeKind::Variant if data0 == 0 => Err(GenerateError::Malformed),
        TypeKind::Variant => Ok(cast::widen_u32_to_usize(data0)),
        TypeKind::Composite | TypeKind::Tuple => Ok(usize::from(data0 != 0)),
        TypeKind::Sequence | TypeKind::Array | TypeKind::BitSequence => Ok(1),
        TypeKind::Primitive | TypeKind::Compact => Ok(0),
    }
}

/// Returns the level of tree node `index`; the root is at level zero.
pub fn tree_level(index: u32) -> u32 {
    NonZeroU64::MIN.saturating_add(u64::from(index)).ilog2()
}

/// Returns the ancestor of node `from` `levels` levels up, or `None` when there is none.
pub fn ancestor_index(from: u32, levels: u32) -> Option<u32> {
    let shifted = u64::from(from).checked_add(1)?.checked_shr(levels)?;
    u32::try_from(shifted.checked_sub(1)?).ok()
}

/// Returns the children of node `index`, or `None` when a child index overflows a `u32`.
pub fn tree_children(index: u32) -> Option<[u32; PAIR]> {
    let doubled = index.checked_mul(BRANCHING)?;
    Some([doubled.checked_add(1)?, doubled.checked_add(BRANCHING)?])
}

/// Returns the parent node of `left` and `right`.
pub fn blake3_pair(
    left: &[u8; wire::NODE_BYTES],
    right: &[u8; wire::NODE_BYTES],
) -> [u8; wire::NODE_BYTES] {
    let pair = [*left, *right];
    let mut output = [0_u8; wire::NODE_BYTES];
    hash::blake3_public(pair.as_flattened(), &mut output);
    output
}

/// Returns the metadata digest of the chain facts `info` and the roots.
///
/// # Errors
///
/// [`EncodeError::OutputTooSmall`] when a length prefix exceeds a compact's widest encoding.
pub fn digest_from_info(
    info: &DigestFields<'_>,
    roots: &DigestInput,
) -> Result<[u8; wire::NODE_BYTES], EncodeError> {
    let mut buffer = [0_u8; DIGEST_STACK_BYTES];
    if let Some(written) = encode_digest_into(info, roots, &mut buffer)
        && let Some(encoded) = buffer.get(..written)
    {
        let mut output = [0_u8; wire::NODE_BYTES];
        hash::blake3_public(encoded, &mut output);
        return Ok(output);
    }
    digest_from_info_streaming(info, roots)
}

/// Encodes `info` and `roots` into `buffer` when they fit, returning the byte count.
fn encode_digest_into(
    info: &DigestFields<'_>,
    roots: &DigestInput,
    buffer: &mut [u8],
) -> Option<usize> {
    let mut written: usize = 0;
    write_slice(&[DIGEST_VERSION], buffer, &mut written)?;
    write_slice(&roots.type_information_tree_root, buffer, &mut written)?;
    write_slice(&roots.extrinsic_metadata_hash, buffer, &mut written)?;
    write_slice(&info.spec_version.to_le_bytes(), buffer, &mut written)?;
    write_text(info.spec_name, buffer, &mut written)?;
    write_slice(&info.base58_prefix.to_le_bytes(), buffer, &mut written)?;
    write_slice(&[info.decimals], buffer, &mut written)?;
    write_text(info.token_symbol, buffer, &mut written)?;
    Some(written)
}

/// Appends `bytes` into `buffer` at `written`, advancing `written`.
fn write_slice(bytes: &[u8], buffer: &mut [u8], written: &mut usize) -> Option<()> {
    let end = written.checked_add(bytes.len())?;
    let slot = buffer.get_mut(*written..end)?;
    #[expect(
        clippy::disallowed_methods,
        reason = "slot has exact length bytes.len() from checked range *written..end"
    )]
    slot.copy_from_slice(bytes);
    *written = end;
    Some(())
}

/// Appends a compact length prefix and `bytes` into `buffer` at `written`.
fn write_text(bytes: &[u8], buffer: &mut [u8], written: &mut usize) -> Option<()> {
    let rest = buffer.get_mut(*written..)?;
    let prefix = compact::encode_into(cast::widen_usize_to_u128(bytes.len()), rest).ok()?;
    *written = written.checked_add(prefix)?;
    write_slice(bytes, buffer, written)
}

/// Streaming fallback for [`digest_from_info`] when chain facts exceed [`DIGEST_STACK_BYTES`].
// reason: keeps the 1,800 B streaming Blake3 state off the common-case stack frame on Cortex-M33.
#[cold]
#[inline(never)]
fn digest_from_info_streaming(
    info: &DigestFields<'_>,
    roots: &DigestInput,
) -> Result<[u8; wire::NODE_BYTES], EncodeError> {
    let mut state = hash::blake3::Blake3::EMPTY;
    state.update_public(&[DIGEST_VERSION]);
    state.update_public(&roots.type_information_tree_root);
    state.update_public(&roots.extrinsic_metadata_hash);
    state.update_public(&info.spec_version.to_le_bytes());
    update_text(&mut state, info.spec_name)?;
    state.update_public(&info.base58_prefix.to_le_bytes());
    state.update_public(&[info.decimals]);
    update_text(&mut state, info.token_symbol)?;
    let mut output = [0_u8; wire::NODE_BYTES];
    state.finalize_public(&mut output);
    Ok(output)
}

/// Returns the chain facts of `metadata` with the token's `decimals` and `token_symbol`.
pub const fn digest_info<'bytes>(
    metadata: &Metadata<'bytes>,
    decimals: u8,
    token_symbol: &'bytes [u8],
) -> DigestFields<'bytes> {
    DigestFields {
        spec_version: metadata.spec_version(),
        spec_name: metadata.spec_name(),
        base58_prefix: metadata.ss58_prefix(),
        decimals,
        token_symbol,
    }
}

/// Returns the RFC-0078 digest of `metadata` with the token's `decimals` and `token_symbol`.
pub fn metadata_hash(
    metadata: &Metadata<'_>,
    decimals: u8,
    token_symbol: &[u8],
    scratch: &mut [u8],
) -> Result<[u8; wire::NODE_BYTES], GenerateError> {
    if str::from_utf8(token_symbol).is_err() {
        return Err(GenerateError::InvalidTokenSymbol);
    }
    let measurement = measure_tree(metadata)?;
    let built = write_tree(metadata, &measurement, scratch)?;
    let info = digest_info(metadata, decimals, token_symbol);
    let Ok(digest) = digest_from_info(&info, &built.roots) else {
        return Err(GenerateError::Malformed);
    };
    Ok(digest)
}

/// Measures the tree of `metadata`.
pub fn measure_tree(metadata: &Metadata<'_>) -> Result<TreeMeasurement, GenerateError> {
    let mut leaf_count: usize = 0;
    let mut temporary: usize = 0;
    let mut leaves = LeafCursor::new(metadata);
    // Bound: visits each metadata leaf at most once until `leaves` ends.
    while let Some(found) = leaves.next_leaf()? {
        leaf_count = leaf_count.checked_add(1).ok_or(GenerateError::Overflow)?;
        temporary = temporary.max(leaf_len(metadata, &found)?);
    }
    if leaf_count == 0 {
        return Err(GenerateError::MissingLeaf);
    }
    let mut size = Sink::counting();
    leaf::encode_extrinsic_metadata(metadata, &mut size)?;
    temporary = temporary.max(size.written());
    let tree_bytes =
        tree_length(leaf_count)?.checked_mul(wire::NODE_BYTES).ok_or(GenerateError::Overflow)?;
    let scratch = temporary.checked_add(tree_bytes).ok_or(GenerateError::Overflow)?;
    Ok(TreeMeasurement { leaf_count, temporary, scratch })
}

/// Writes the tree of `metadata` into `scratch` and returns it with its roots.
pub fn write_tree<'scratch>(
    metadata: &Metadata<'_>,
    measurement: &TreeMeasurement,
    scratch: &'scratch mut [u8],
) -> Result<BuiltTree<'scratch>, GenerateError> {
    let scratch = scratch.get_mut(..measurement.scratch).ok_or(GenerateError::ScratchTooSmall)?;
    let (temporary, tree) = scratch
        .split_at_mut_checked(measurement.temporary)
        .ok_or(GenerateError::ScratchTooSmall)?;
    let (tree, rest) = tree.as_chunks_mut::<{ wire::NODE_BYTES }>();
    if !rest.is_empty() || tree.len() != tree_length(measurement.leaf_count)? {
        return Err(GenerateError::Malformed);
    }
    fill_tree(metadata, measurement.leaf_count, temporary, tree)?;
    let mut extrinsic = Sink::into(temporary);
    leaf::encode_extrinsic_metadata(metadata, &mut extrinsic)?;
    let written = extrinsic.written();
    let mut extrinsic_metadata_hash = [0_u8; wire::NODE_BYTES];
    let encoded = temporary.get(..written).ok_or(GenerateError::Malformed)?;
    hash::blake3_public(encoded, &mut extrinsic_metadata_hash);
    let &type_information_tree_root = tree.first().ok_or(GenerateError::MissingLeaf)?;
    let roots = DigestInput { type_information_tree_root, extrinsic_metadata_hash };
    Ok(BuiltTree { nodes: tree, roots })
}

/// Returns the number of nodes of a tree of `leaf_count` leaves.
pub(crate) fn tree_length(leaf_count: usize) -> Result<usize, GenerateError> {
    if leaf_count == 0 {
        return Err(GenerateError::MissingLeaf);
    }
    let doubled = leaf_count.checked_mul(PAIR).ok_or(GenerateError::Overflow)?;
    doubled.checked_sub(1).ok_or(GenerateError::Overflow)
}

/// Returns the encoded size of a leaf.
pub(crate) fn leaf_len(
    metadata: &Metadata<'_>,
    found: &MerkleLeaf<'_>,
) -> Result<usize, GenerateError> {
    let mut size = Sink::counting();
    leaf::write_lookup(metadata, &found.path, found.dense_id, &found.type_def, &mut size)?;
    Ok(size.written())
}

/// Hashes every leaf into the last `leaf_count` nodes and every parent from its children.
fn fill_tree(
    metadata: &Metadata<'_>,
    leaf_count: usize,
    temporary: &mut [u8],
    tree: &mut [[u8; wire::NODE_BYTES]],
) -> Result<(), GenerateError> {
    let leaves_start = leaf_count.checked_sub(1).ok_or(GenerateError::MissingLeaf)?;
    let mut leaves = LeafCursor::new(metadata);
    let mut ordinal: usize = 0;
    // Bound: visits each metadata leaf at most once until `leaves` ends or reaches `leaf_count`.
    while let Some(found) = leaves.next_leaf()? {
        if ordinal >= leaf_count {
            return Err(GenerateError::Malformed);
        }
        let mut output = Sink::into(temporary);
        leaf::write_lookup(metadata, &found.path, found.dense_id, &found.type_def, &mut output)?;
        let written = output.written();
        let position = leaves_start.checked_add(ordinal).ok_or(GenerateError::Overflow)?;
        let node = tree.get_mut(position).ok_or(GenerateError::Malformed)?;
        hash::blake3_public(temporary.get(..written).ok_or(GenerateError::Malformed)?, node);
        ordinal = ordinal.checked_add(1).ok_or(GenerateError::Overflow)?;
    }
    if ordinal != leaf_count {
        return Err(GenerateError::Malformed);
    }
    hash_parents(tree)
}

/// Hashes every parent of a tree whose leaves are set, from the last pair up.
pub(crate) fn hash_parents(tree: &mut [[u8; wire::NODE_BYTES]]) -> Result<(), GenerateError> {
    let Some(mut index) = tree.len().checked_sub(PAIR) else { return Ok(()) };
    // Bound: each pass subtracts `PAIR` (2) from `index` until 0.
    while index != 0 {
        let left = *tree.get(index).ok_or(GenerateError::Malformed)?;
        let right_index = index.checked_add(1).ok_or(GenerateError::Overflow)?;
        let right = *tree.get(right_index).ok_or(GenerateError::Malformed)?;
        let parent = index.checked_sub(1).ok_or(GenerateError::Malformed)? / PAIR;
        *tree.get_mut(parent).ok_or(GenerateError::Malformed)? = blake3_pair(&left, &right);
        index = index.saturating_sub(PAIR);
    }
    Ok(())
}

/// Hashes a compact length and `bytes`.
fn update_text(state: &mut hash::blake3::Blake3, bytes: &[u8]) -> Result<(), EncodeError> {
    let mut prefix = [0_u8; compact::MAX_ENCODED_BYTES];
    let written = compact::encode_into(cast::widen_usize_to_u128(bytes.len()), &mut prefix)?;
    state.update_public(prefix.get(..written).ok_or(EncodeError::OutputTooSmall)?);
    state.update_public(bytes);
    Ok(())
}

/// Returns the bit set of the variant indexes of `variants` and whether they appear in strictly
/// ascending index order.
fn index_variants(variants: &Variants<'_>) -> Result<([u8; INDEX_SET_BYTES], bool), GenerateError> {
    let mut indexes = [0_u8; INDEX_SET_BYTES];
    let mut ascending = true;
    let mut previous: Option<u8> = None;
    for variant in variants {
        let index = variant.map_err(GenerateError::view)?.index;
        if previous.is_some_and(|prior| index <= prior) {
            ascending = false;
        }
        previous = Some(index);
        let byte = indexes.get_mut(usize::from(index / BITS_PER_BYTE));
        let byte = byte.ok_or(GenerateError::Malformed)?;
        let mask = 1_u8.checked_shl(u32::from(index % BITS_PER_BYTE));
        let mask = mask.ok_or(GenerateError::Malformed)?;
        if *byte & mask != 0 {
            return Err(GenerateError::Malformed);
        }
        *byte |= mask;
    }
    Ok((indexes, ascending))
}

/// Returns the leaf of a type that is not an enum, or `None` for a synthetic type.
const fn single_leaf<'bytes>(definition: &TypeDef<'bytes>) -> Option<LeafDef<'bytes>> {
    match *definition {
        TypeDef::Composite(fields) if !fields.is_empty() => Some(LeafDef::Composite(fields)),
        TypeDef::Tuple(items) if !items.is_empty() => Some(LeafDef::Tuple(items)),
        TypeDef::Sequence(item) => Some(LeafDef::Sequence(item)),
        TypeDef::Array { len, ty } => Some(LeafDef::Array { len, ty }),
        TypeDef::BitSequence(definition) => Some(LeafDef::BitSequence(definition)),
        TypeDef::Composite(_)
        | TypeDef::Tuple(_)
        | TypeDef::Variant(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_) => None,
    }
}

/// Returns whether the bit set holds `index`.
fn has_index(indexes: &[u8; INDEX_SET_BYTES], index: u8) -> bool {
    let shift = u32::from(index % BITS_PER_BYTE);
    let byte = indexes.get(usize::from(index / BITS_PER_BYTE));
    byte.and_then(|bits| bits.checked_shr(shift)).is_some_and(|bits| bits & 1 == 1)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;

    /// Returns the BLAKE3 hash of `input`.
    fn blake3(input: &[u8]) -> [u8; wire::NODE_BYTES] {
        let mut output = [0_u8; wire::NODE_BYTES];
        hash::blake3(input, &mut output);
        output
    }

    /// Returns the 32 bytes of lowercase hex `text`.
    fn hex(text: &str) -> [u8; wire::NODE_BYTES] {
        let mut output = [0_u8; wire::NODE_BYTES];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        // reason: the test hex is 64 digits, one pair per output byte.
        for (byte, pair) in output.iter_mut().zip(pairs) {
            *byte = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        output
    }

    #[test]
    fn digest_field_order_is_exact() {
        let info = DigestFields {
            spec_version: 1,
            spec_name: b"unit",
            base58_prefix: 42,
            decimals: 9,
            token_symbol: b"TAO",
        };
        let roots = DigestInput {
            type_information_tree_root: [1; wire::NODE_BYTES],
            extrinsic_metadata_hash: [2; wire::NODE_BYTES],
        };
        let mut encoded = Vec::from([1_u8]);
        encoded.extend_from_slice(&[1; wire::NODE_BYTES]);
        encoded.extend_from_slice(&[2; wire::NODE_BYTES]);
        encoded.extend_from_slice(&1_u32.to_le_bytes());
        encoded.extend_from_slice(&[16, b'u', b'n', b'i', b't']);
        encoded.extend_from_slice(&42_u16.to_le_bytes());
        encoded.extend_from_slice(&[9, 12, b'T', b'A', b'O']);
        assert_eq!(digest_from_info(&info, &roots), Ok(blake3(&encoded)));
    }

    #[test]
    fn one_leaf_and_odd_leaf_geometry_matches_polkadot_api() {
        let one = hex("2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213");
        assert_eq!(tree_length(1), Ok(1));
        assert_eq!(blake3(&[0]), one);
        let expected = [
            "6b8177d84ae0a6fb90970fcde57ee91f4cf09f3cf70c9475cf5265b34841ce93",
            "7c395966d08f12e9a96b253f77fda8c7c99e75403f68b2c9b98a3f64b95881a5",
            "2643fa74cd323c0d80963207ac617d364087e2075e1aa60ba1c9ef461cd28a7e",
            "0c1a3581e223a13cf90b04386a100184e7c614c528c0129f70b58fb57b3f117a",
            "2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213",
            "48fc721fbbc172e0925fa27af1671de225ba927134802998b10a1568a188652b",
            "ab13bedf42e84bae0f7c62c7dd6a8ada571e8829bed6ea558217f0361b5e25d0",
            "e1e0e81d6ea39b0cf8b86ffd440921011f57400cbc3f76a8a171906a9b8d7505",
            "0c389a743e34fda435fbd575bb889dbc0d3e66b9f9d81e00be33b7188509e7eb",
        ]
        .map(hex);
        let mut actual = [[0_u8; wire::NODE_BYTES]; 9];
        // reason: the five leaves fill the last five of the nine nodes.
        for (slot, byte) in actual[4..].iter_mut().zip(0_u8..) {
            *slot = blake3(&[byte]);
        }
        for index in (1..=7).rev().step_by(2) {
            actual[(index - 1) / 2] = blake3_pair(&actual[index], &actual[index + 1]);
        }
        assert_eq!(tree_length(5), Ok(9));
        assert_eq!(actual, expected);
    }
}
