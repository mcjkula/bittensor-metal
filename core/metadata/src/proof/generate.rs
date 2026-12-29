//! Generation of the RFC-0078 proof of a transaction's parts or of a typed value: the leaves the
//! value reaches, the sibling hashes that rebuild the root, the extrinsic metadata and the chain
//! facts.

use bittensor_scale::compact;

use crate::cast;
use crate::decode::encoding::CallEncoding;
use crate::decode::open::Metadata;
use crate::depth::Depth;
use crate::proof::leaf::{self, Sink};
use crate::proof::merkle::{self, LeafCursor, MerkleLeaf, TreeMeasurement};
use crate::proof::siblings::{NodeVisit, ProofNodeTraversal};
use crate::proof::wire::{self, DigestFields};
use crate::proof::{GenerateError, graph};
use crate::registry::field::Fields;
use crate::registry::{TypeDef, TypeId};
use crate::value::walk::{self, HitSet, Target};

/// Words of the included-leaf ordinal bit set (512 bytes -> 4,096 leaves).
const ORDINAL_WORDS: usize = 64;

/// Bits per word of the included-leaf ordinal bit set.
const ORDINAL_WORD_BITS: usize = 64;

/// Maximum leaf count indexed by the stack ordinal bit set.
const ORDINAL_BITS: usize = ORDINAL_WORDS * ORDINAL_WORD_BITS;

/// Envelope version byte of a value proof.
const ENVELOPE_VERSION: u8 = 1;

/// Reference tag of a type of the proof, which an envelope's root is.
const PER_ID: u8 = 22;

/// Bytes of an envelope ahead of the compact root id: the version and the reference tag.
const ENVELOPE_TAG_BYTES: usize = 2;

/// Bytes of a tree index in a proof.
const INDEX_BYTES: usize = 4;

/// The call of a second transaction, such as the inner call of a wrapper, whose leaves the proof
/// also includes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallInput<'bytes> {
    /// The call.
    pub call: CallEncoding,
    /// Its explicit extension values.
    pub extension: &'bytes [u8],
    /// Its implicit extension values.
    pub implicit: &'bytes [u8],
}

/// A transaction's call and extension values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionParts<'bytes> {
    /// The call.
    pub call: &'bytes [u8],
    /// The explicit extension values.
    pub extension: &'bytes [u8],
    /// The implicit extension values.
    pub implicit: &'bytes [u8],
}

/// A written proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Written {
    /// Bytes written.
    pub len: usize,
    /// The metadata digest.
    pub digest: [u8; wire::NODE_BYTES],
}

/// A measured proof, ready to write.
#[derive(Debug, Clone)]
pub struct Generator<'metadata, 'bytes> {
    /// The metadata.
    metadata: &'metadata Metadata<'bytes>,
    /// What the proof covers.
    input: ProofInput<'bytes>,
    /// A second call a transaction proof covers.
    additional: Option<CallInput<'bytes>>,
    /// The chain facts.
    info: DigestFields<'bytes>,
    /// The section sizes.
    measurement: ProofMeasurement,
    /// Bytes of the envelope before the proof: none for a transaction proof.
    prefix_len: usize,
}

/// The extrinsic types a transaction proof always includes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ExtrinsicTypes {
    /// Type of the call.
    call: TypeId,
    /// Type of the address of a signed extrinsic.
    address: TypeId,
    /// Type of the signature of a signed extrinsic.
    signature: TypeId,
}

/// What a proof covers.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ProofInput<'bytes> {
    /// A transaction's parts.
    Transaction {
        /// The extrinsic types.
        types: ExtrinsicTypes,
        /// The call and extension values.
        parts: TransactionParts<'bytes>,
    },
    /// A value of a type.
    Value {
        /// The type.
        root: TypeId,
        /// The type's rank among the types an extrinsic reaches.
        per_id: u32,
        /// The encoded value.
        encoded: &'bytes [u8],
    },
}

/// The sizes of a proof's sections.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ProofMeasurement {
    /// The tree.
    tree: TreeMeasurement,
    /// Leaves the proof includes.
    included_leaf_count: usize,
    /// Leaf ordinal at which proof order starts.
    rotation_ordinal: usize,
    /// Sibling hashes the proof includes.
    node_count: usize,
    /// Bytes of the leaves.
    leaf_section_len: usize,
    /// Bytes of the leaf indexes.
    index_section_len: usize,
    /// Bytes of the sibling hashes.
    node_section_len: usize,
    /// Bytes of the extrinsic metadata and the chain facts.
    tail_len: usize,
    /// Bytes of the proof.
    output_len: usize,
}

/// The counts that fix a proof's section sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sections {
    /// Leaves the proof includes.
    included_leaf_count: usize,
    /// Bytes of those leaves.
    included_leaf_bytes: usize,
    /// Sibling hashes the proof includes.
    node_count: usize,
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One included leaf and its ordinal among all leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ProofLeaf<'bytes> {
    /// Ordinal among all leaves.
    ordinal: usize,
    /// The leaf.
    item: MerkleLeaf<'bytes>,
}

/// Cursor over the included leaves in proof order: from the rotation ordinal to the last leaf,
/// then from the first.
struct ProofLeaves<'generator, 'hits, 'metadata, 'bytes> {
    /// The generator.
    generator: &'generator Generator<'metadata, 'bytes>,
    /// Precomputed hit set when it did not overflow.
    hits: Option<&'hits HitSet>,
    /// The leaves.
    leaves: LeafCursor<'metadata, 'bytes>,
    /// Ordinal of the next leaf.
    leaf_ordinal: usize,
    /// Included leaves returned.
    emitted: usize,
    /// Whether the leaves before the rotation ordinal are being visited.
    prefix: bool,
}

/// The four sections of a proof, each written by its own sink.
struct SectionSinks<'leaf, 'index, 'node, 'tail> {
    /// The leaves.
    leaves: Sink<'leaf>,
    /// The leaf indexes.
    indexes: Sink<'index>,
    /// The sibling hashes.
    nodes: Sink<'node>,
    /// The extrinsic metadata and the chain facts.
    tail: Sink<'tail>,
}

impl<'metadata, 'bytes> Generator<'metadata, 'bytes> {
    // laws: unverified -- indexes slice tail via core::slice::get
    /// Checks a transaction's call and extension values against `metadata`, and measures their
    /// proof. With `additional`, the proof also covers a second call and its extension values.
    pub fn transaction(
        metadata: &'metadata Metadata<'bytes>,
        parts: &TransactionParts<'bytes>,
        additional: Option<&CallInput<'bytes>>,
        info: &DigestFields<'bytes>,
    ) -> Result<Self, GenerateError> {
        let header = metadata.extrinsic().map_err(GenerateError::query)?.header;
        let types = ExtrinsicTypes {
            call: header.call_ty,
            address: header.address_ty,
            signature: header.signature_ty,
        };
        let input = ProofInput::Transaction { types, parts: *parts };
        Self::measured(metadata, input, additional, info)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Checks that `encoded` is one value of `root`, and measures the envelope of its proof.
    pub fn value(
        metadata: &'metadata Metadata<'bytes>,
        root: TypeId,
        encoded: &'bytes [u8],
        info: &DigestFields<'bytes>,
    ) -> Result<Self, GenerateError> {
        if metadata.path(root).map_err(GenerateError::query)?.is_empty() {
            return Err(GenerateError::InvalidField);
        }
        let input = ProofInput::Value { root, per_id: 0, encoded };
        Self::measured(metadata, input, None, info)
    }

    /// Returns the scratch bytes [`Self::write`] needs.
    pub const fn scratch_len(&self) -> usize {
        self.measurement.tree.scratch
    }

    /// Returns the bytes of the proof, with its envelope for a value.
    pub fn output_len(&self) -> Result<usize, GenerateError> {
        self.prefix_len.checked_add(self.measurement.output_len).ok_or(GenerateError::Overflow)
    }

    // laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
    /// Writes the proof into `output` with `scratch` for the tree, and returns its length and
    /// the metadata digest.
    pub fn write(&self, scratch: &mut [u8], output: &mut [u8]) -> Result<Written, GenerateError> {
        let output_len = self.output_len()?;
        if scratch.len() < self.scratch_len() {
            return Err(GenerateError::ScratchTooSmall);
        }
        let output = output.get_mut(..output_len).ok_or(GenerateError::OutputTooSmall)?;
        let (prefix, proof) =
            output.split_at_mut_checked(self.prefix_len).ok_or(GenerateError::OutputTooSmall)?;
        if let ProofInput::Value { root: _, per_id, encoded: _ } = &self.input {
            let mut envelope = Sink::into(prefix);
            envelope.byte(ENVELOPE_VERSION)?;
            envelope.byte(PER_ID)?;
            envelope.compact(u128::from(*per_id))?;
        }
        let built = merkle::write_tree(self.metadata, &self.measurement.tree, scratch)?;
        self.write_proof_bytes(built.nodes, proof)?;
        let Ok(digest) = merkle::digest_from_info(&self.info, &built.roots) else {
            return Err(GenerateError::Malformed);
        };
        Ok(Written { len: output_len, digest })
    }

    /// Measures the proof of `input`.
    fn measured(
        metadata: &'metadata Metadata<'bytes>,
        input: ProofInput<'bytes>,
        additional: Option<&CallInput<'bytes>>,
        info: &DigestFields<'bytes>,
    ) -> Result<Self, GenerateError> {
        let empty = ProofMeasurement {
            tree: TreeMeasurement { leaf_count: 0, temporary: 0, scratch: 0 },
            included_leaf_count: 0,
            rotation_ordinal: 0,
            node_count: 0,
            leaf_section_len: 0,
            index_section_len: 0,
            node_section_len: 0,
            tail_len: 0,
            output_len: 0,
        };
        let additional = additional.copied();
        let mut generator =
            Self { metadata, input, additional, info: *info, measurement: empty, prefix_len: 0 };
        generator.measure_sections()?;
        Ok(generator)
    }

    /// Validates inputs, chain facts, and envelope prefix, collecting all reached proof types and
    /// enum variants into `hits` in a single pass.
    // reason: keeps `walk::collect_at_depth` and `collect_types` stack frames separate from
    // `LeafCursor` and `ProofNodeTraversal`, saving 4 KB peak stack on Cortex-M33.
    #[inline(never)]
    fn validate_and_collect_hits(&mut self, hits: &mut HitSet) -> Result<(), GenerateError> {
        match &mut self.input {
            ProofInput::Transaction { types, parts } => {
                let rest = walk::collect_at_depth(
                    self.metadata,
                    types.call,
                    parts.call,
                    hits,
                    Depth::ROOT,
                )
                .map_err(GenerateError::walk)?;
                if !rest.is_empty() {
                    return Err(GenerateError::Malformed);
                }
                collect_extensions(self.metadata, parts.extension, parts.implicit, hits)?;
                if let Some(second) = &self.additional {
                    collect_extensions(self.metadata, second.extension, second.implicit, hits)?;
                }
                graph::collect_types(self.metadata, types.address, hits)?;
                graph::collect_types(self.metadata, types.signature, hits)?;
                if let Some(second) = &self.additional {
                    collect_additional_call(self.metadata, types.call, second.call, hits)?;
                }
            }
            ProofInput::Value { root, per_id, encoded } => {
                let rest = walk::collect_at_depth(self.metadata, *root, encoded, hits, Depth::ROOT)
                    .map_err(GenerateError::walk)?;
                if !rest.is_empty() {
                    return Err(GenerateError::Malformed);
                }
                let dense = self
                    .metadata
                    .extrinsic_type_dense(*root)
                    .map_err(GenerateError::query)?
                    .ok_or(GenerateError::MissingLeaf)?;
                let prefix_len = compact::byte_len(u128::from(dense))
                    .checked_add(ENVELOPE_TAG_BYTES)
                    .ok_or(GenerateError::Overflow)?;
                *per_id = dense;
                self.prefix_len = prefix_len;
            }
        }
        Ok(())
    }

    /// Collects all reached proof types and enum variants in one walk of the validated inputs.
    // reason: keeps `walk::collect_at_depth` and `collect_types` stack frames separate from
    // `LeafCursor` and `ProofNodeTraversal`, saving 4 KB peak stack on Cortex-M33.
    #[inline(never)]
    fn collect_hits(&self, hits: &mut HitSet) -> Result<(), GenerateError> {
        match &self.input {
            ProofInput::Transaction { types, parts } => {
                let rest = walk::collect_at_depth(
                    self.metadata,
                    types.call,
                    parts.call,
                    hits,
                    Depth::ROOT,
                )
                .map_err(GenerateError::walk)?;
                if !rest.is_empty() {
                    return Err(GenerateError::Malformed);
                }
                graph::collect_types(self.metadata, types.address, hits)?;
                graph::collect_types(self.metadata, types.signature, hits)?;
                collect_extensions(self.metadata, parts.extension, parts.implicit, hits)?;
                if let Some(second) = &self.additional {
                    collect_additional_call(self.metadata, types.call, second.call, hits)?;
                    collect_extensions(self.metadata, second.extension, second.implicit, hits)?;
                }
            }
            ProofInput::Value { root, per_id: _, encoded } => {
                let rest = walk::collect_at_depth(self.metadata, *root, encoded, hits, Depth::ROOT)
                    .map_err(GenerateError::walk)?;
                if !rest.is_empty() {
                    return Err(GenerateError::Malformed);
                }
            }
        }
        Ok(())
    }

    /// Returns whether the proof includes `item`, consulting `hits` in O(1) when available.
    fn contains_with(
        &self,
        hits: Option<&HitSet>,
        item: &MerkleLeaf<'_>,
    ) -> Result<bool, GenerateError> {
        if let Some(set) = hits {
            return Ok(set.contains(item.type_id, item.variant_index));
        }
        self.contains(item)
    }

    /// Validates chain facts before allocating the hit-set, collects reached types, and measures
    /// the tree and proof sections.
    fn measure_sections(&mut self) -> Result<(), GenerateError> {
        let _: u8 = validate_digest_info(&self.info)?;
        self.measure_sections_checked()
    }

    /// Collects reached types in `HitSet` and measures the tree and proof sections.
    // reason: releases the 1,032-byte `HitSet` stack frame before `write`, and keeps it
    // unallocated when `validate_digest_info` rejects invalid chain facts.
    #[inline(never)]
    fn measure_sections_checked(&mut self) -> Result<(), GenerateError> {
        let mut hits = HitSet::EMPTY;
        self.validate_and_collect_hits(&mut hits)?;
        let active_hits = if hits.overflowed() { None } else { Some(&hits) };
        self.measure_leaves(active_hits)
    }

    /// Walks the metadata's leaves once to measure the tree and proof sections.
    // reason: keeps the 512-byte `ordinals` table and `LeafCursor` off `measure_sections_checked`'s
    // stack frame while `validate_and_collect_hits` and `walk::core` run on Cortex-M33.
    #[inline(never)]
    fn measure_leaves(&mut self, active_hits: Option<&HitSet>) -> Result<(), GenerateError> {
        let mut leaf_count: usize = 0;
        let mut temporary: usize = 0;
        let mut included_leaf_count: usize = 0;
        let mut last_included: usize = 0;
        let mut included_leaf_bytes: usize = 0;
        let mut ordinals = [0_u64; ORDINAL_WORDS];
        let mut leaves = LeafCursor::new(self.metadata);
        // Bound: visits each metadata leaf at most once until `leaves` ends.
        while let Some(item) = leaves.next_leaf()? {
            let ordinal = leaf_count;
            leaf_count = add(leaf_count, 1)?;
            let size = merkle::leaf_len(self.metadata, &item)?;
            temporary = temporary.max(size);
            if self.contains_with(active_hits, &item)? {
                last_included = ordinal;
                included_leaf_count = add(included_leaf_count, 1)?;
                included_leaf_bytes = add(included_leaf_bytes, size)?;
                mark_ordinal_bit(&mut ordinals, ordinal);
            }
        }
        if leaf_count == 0 || included_leaf_count == 0 {
            return Err(GenerateError::MissingLeaf);
        }
        let mut tail = Sink::counting();
        leaf::encode_extrinsic_metadata(self.metadata, &mut tail)?;
        temporary = temporary.max(tail.written());
        let tree_bytes = merkle::tree_length(leaf_count)?
            .checked_mul(wire::NODE_BYTES)
            .ok_or(GenerateError::Overflow)?;
        let scratch = add(temporary, tree_bytes)?;
        let tree = TreeMeasurement { leaf_count, temporary, scratch };
        let rotation_ordinal = rotation_ordinal(leaf_count, last_included)?;
        self.measurement = ProofMeasurement {
            tree,
            included_leaf_count,
            rotation_ordinal,
            node_count: 0,
            leaf_section_len: 0,
            index_section_len: 0,
            node_section_len: 0,
            tail_len: 0,
            output_len: 0,
        };
        let node_count = if leaf_count <= ORDINAL_BITS {
            proof_node_count_from_bits(&ordinals, leaf_count, rotation_ordinal)?
        } else {
            self.proof_node_count(active_hits)?
        };
        let sections = Sections { included_leaf_count, included_leaf_bytes, node_count };
        encode_digest_info(&self.info, &mut tail)?;
        self.measurement = sections.measurement(&self.measurement, tail.written())?;
        Ok(())
    }

    /// Returns whether the proof includes `item`.
    fn contains(&self, item: &MerkleLeaf<'_>) -> Result<bool, GenerateError> {
        let target = Target { ty: item.type_id, variant_index: item.variant_index };
        match &self.input {
            ProofInput::Transaction { types, parts } => {
                if let Some(second) = &self.additional
                    && second_call_includes(self.metadata, types.call, second, item)?
                {
                    return Ok(true);
                }
                transaction_includes(self.metadata, *types, parts, item)
            }
            ProofInput::Value { root, per_id: _, encoded } => {
                walk::contains(self.metadata, *root, encoded, target).map_err(GenerateError::walk)
            }
        }
    }

    /// Counts the sibling hashes the proof includes.
    fn proof_node_count(&self, hits: Option<&HitSet>) -> Result<usize, GenerateError> {
        let mut visit = NodeVisit::Count(0);
        let mut traversal = ProofNodeTraversal::START;
        let mut included = ProofLeaves::new(self, hits);
        // Bound: emits at most `included_leaf_count` leaves before `included` ends.
        while let Some(proof_leaf) = included.next_leaf()? {
            traversal.advance(self.tree_index(&proof_leaf)?, &mut visit)?;
        }
        traversal.finish(&mut visit)?;
        let NodeVisit::Count(count) = visit else { return Err(GenerateError::Malformed) };
        Ok(count)
    }

    /// Returns the tree index of an included leaf.
    fn tree_index(&self, proof_leaf: &ProofLeaf<'_>) -> Result<u32, GenerateError> {
        let leaves_start = self.measurement.tree.leaf_count.checked_sub(1);
        let index = add(leaves_start.ok_or(GenerateError::MissingLeaf)?, proof_leaf.ordinal)?;
        let Ok(index) = u32::try_from(index) else { return Err(GenerateError::Overflow) };
        Ok(index)
    }

    /// Writes the leaves, indexes, sibling hashes, extrinsic metadata and chain facts.
    fn write_proof_bytes(
        &self,
        tree: &[[u8; wire::NODE_BYTES]],
        output: &mut [u8],
    ) -> Result<(), GenerateError> {
        let sizes = &self.measurement;
        let (leaf_bytes, rest) = split(sizes.leaf_section_len, output)?;
        let (index_bytes, rest) = split(sizes.index_section_len, rest)?;
        let (node_bytes, tail_bytes) = split(sizes.node_section_len, rest)?;
        if tail_bytes.len() != sizes.tail_len {
            return Err(GenerateError::ProofGeometryMismatch);
        }
        let mut sinks = SectionSinks {
            leaves: Sink::into(leaf_bytes),
            indexes: Sink::into(index_bytes),
            nodes: Sink::into(node_bytes),
            tail: Sink::into(tail_bytes),
        };
        let count = cast::widen_usize_to_u128(sizes.included_leaf_count);
        sinks.leaves.compact(count)?;
        sinks.indexes.compact(count)?;
        sinks.nodes.compact(cast::widen_usize_to_u128(sizes.node_count))?;
        self.write_leaves_and_nodes(&mut sinks, tree)?;
        leaf::encode_extrinsic_metadata(self.metadata, &mut sinks.tail)?;
        encode_digest_info(&self.info, &mut sinks.tail)?;
        let leaves_exact = sinks.leaves.written() == sizes.leaf_section_len;
        let indexes_exact = sinks.indexes.written() == sizes.index_section_len;
        let nodes_exact = sinks.nodes.written() == sizes.node_section_len;
        let tail_exact = sinks.tail.written() == sizes.tail_len;
        let heads_exact = leaves_exact && indexes_exact;
        if !(heads_exact && nodes_exact && tail_exact) {
            return Err(GenerateError::ProofGeometryMismatch);
        }
        Ok(())
    }

    /// Writes each included leaf, its tree index and the sibling hashes on its way.
    // reason: keeps the 1,032-byte `HitSet` stack frame separate from `measure_sections` in callers.
    #[inline(never)]
    fn write_leaves_and_nodes(
        &self,
        sinks: &mut SectionSinks<'_, '_, '_, '_>,
        tree: &[[u8; wire::NODE_BYTES]],
    ) -> Result<(), GenerateError> {
        let mut hits = HitSet::EMPTY;
        self.collect_hits(&mut hits)?;
        let active_hits = if hits.overflowed() { None } else { Some(&hits) };
        let mut traversal = ProofNodeTraversal::START;
        let mut visit = NodeVisit::Write { section: &mut sinks.nodes, tree };
        let mut included = ProofLeaves::new(self, active_hits);
        // Bound: emits at most `included_leaf_count` leaves before `included` ends.
        while let Some(proof_leaf) = included.next_leaf()? {
            let item = &proof_leaf.item;
            leaf::write_lookup(
                self.metadata,
                &item.path,
                item.dense_id,
                &item.type_def,
                &mut sinks.leaves,
            )?;
            let tree_index = self.tree_index(&proof_leaf)?;
            sinks.indexes.bytes(&tree_index.to_le_bytes())?;
            traversal.advance(tree_index, &mut visit)?;
        }
        traversal.finish(&mut visit)
    }
}

impl Sections {
    /// Returns `counted` with the section sizes, the tail being `tail_len` bytes.
    fn measurement(
        &self,
        counted: &ProofMeasurement,
        tail_len: usize,
    ) -> Result<ProofMeasurement, GenerateError> {
        let count = cast::widen_usize_to_u128(self.included_leaf_count);
        let included_prefix = compact::byte_len(count);
        let node_prefix = compact::byte_len(cast::widen_usize_to_u128(self.node_count));
        let leaf_section_len = add(included_prefix, self.included_leaf_bytes)?;
        let indexes = self.included_leaf_count.checked_mul(INDEX_BYTES);
        let index_section_len = add(included_prefix, indexes.ok_or(GenerateError::Overflow)?)?;
        let nodes = self.node_count.checked_mul(wire::NODE_BYTES).ok_or(GenerateError::Overflow)?;
        let node_section_len = add(node_prefix, nodes)?;
        let proof_len = add(leaf_section_len, index_section_len)?;
        let output_len = add(add(proof_len, node_section_len)?, tail_len)?;
        Ok(ProofMeasurement {
            tree: counted.tree,
            included_leaf_count: counted.included_leaf_count,
            rotation_ordinal: counted.rotation_ordinal,
            node_count: self.node_count,
            leaf_section_len,
            index_section_len,
            node_section_len,
            tail_len,
            output_len,
        })
    }
}

impl<'generator, 'hits, 'metadata, 'bytes> ProofLeaves<'generator, 'hits, 'metadata, 'bytes> {
    /// A cursor over the leaves `generator` includes.
    const fn new(
        generator: &'generator Generator<'metadata, 'bytes>,
        hits: Option<&'hits HitSet>,
    ) -> Self {
        let leaves = LeafCursor::new(generator.metadata);
        Self { generator, hits, leaves, leaf_ordinal: 0, emitted: 0, prefix: false }
    }

    /// Returns the next included leaf.
    fn next_leaf(&mut self) -> Result<Option<ProofLeaf<'bytes>>, GenerateError> {
        let measurement = &self.generator.measurement;
        // Bound: runs at most two passes over metadata leaves until `included_leaf_count` leaves emit.
        while self.emitted != measurement.included_leaf_count {
            if let Some(found) = self.next_in_pass()? {
                self.emitted = add(self.emitted, 1)?;
                return Ok(Some(found));
            }
            if self.prefix || measurement.rotation_ordinal == 0 {
                return Err(GenerateError::Malformed);
            }
            self.prefix = true;
            self.leaves = LeafCursor::new(self.generator.metadata);
            self.leaf_ordinal = 0;
        }
        Ok(None)
    }

    /// Returns the next included leaf of the current pass: at or after the rotation ordinal in
    /// the first pass, before it in the second.
    fn next_in_pass(&mut self) -> Result<Option<ProofLeaf<'bytes>>, GenerateError> {
        let rotation_ordinal = self.generator.measurement.rotation_ordinal;
        if let Some(hits) = self.hits {
            // Bound: visits each mentioned metadata leaf at most once in this pass.
            while let Some((ordinal, item)) =
                self.leaves.next_mentioned_leaf(hits, &mut self.leaf_ordinal)?
            {
                if self.prefix && ordinal >= rotation_ordinal {
                    return Ok(None);
                }
                let in_pass = (ordinal < rotation_ordinal) == self.prefix;
                if in_pass && hits.contains(item.type_id, item.variant_index) {
                    return Ok(Some(ProofLeaf { ordinal, item }));
                }
            }
            return Ok(None);
        }
        // Bound: visits each metadata leaf at most once in this pass.
        while let Some(item) = self.leaves.next_leaf()? {
            let ordinal = self.leaf_ordinal;
            self.leaf_ordinal = add(ordinal, 1)?;
            if self.prefix && ordinal >= rotation_ordinal {
                return Ok(None);
            }
            let in_pass = (ordinal < rotation_ordinal) == self.prefix;
            if in_pass && self.generator.contains(&item)? {
                return Ok(Some(ProofLeaf { ordinal, item }));
            }
        }
        Ok(None)
    }
}

/// Marks the bit for `ordinal` in `ordinals` when it fits in the stack bit set.
fn mark_ordinal_bit(ordinals: &mut [u64; ORDINAL_WORDS], ordinal: usize) {
    let word = ordinal / ORDINAL_WORD_BITS;
    let bit = u32::try_from(ordinal % ORDINAL_WORD_BITS).unwrap_or(0);
    if let Some(slot) = ordinals.get_mut(word) {
        *slot |= 1_u64.wrapping_shl(bit);
    }
}

/// Counts proof sibling hashes directly from the included-leaf ordinal bit set in rotated order.
fn proof_node_count_from_bits(
    ordinals: &[u64; ORDINAL_WORDS],
    leaf_count: usize,
    rotation_ordinal: usize,
) -> Result<usize, GenerateError> {
    let leaves_start = leaf_count.checked_sub(1).ok_or(GenerateError::MissingLeaf)?;
    let mut visit = NodeVisit::Count(0);
    let mut traversal = ProofNodeTraversal::START;
    advance_ordinal_range(
        ordinals,
        rotation_ordinal,
        leaf_count,
        leaves_start,
        &mut traversal,
        &mut visit,
    )?;
    if rotation_ordinal != 0 {
        advance_ordinal_range(
            ordinals,
            0,
            rotation_ordinal,
            leaves_start,
            &mut traversal,
            &mut visit,
        )?;
    }
    traversal.finish(&mut visit)?;
    let NodeVisit::Count(count) = visit else { return Err(GenerateError::Malformed) };
    Ok(count)
}

/// Advances `traversal` for every set bit in `start..end` of `ordinals`.
fn advance_ordinal_range(
    ordinals: &[u64; ORDINAL_WORDS],
    start: usize,
    end: usize,
    leaves_start: usize,
    traversal: &mut ProofNodeTraversal,
    visit: &mut NodeVisit<'_, '_, '_>,
) -> Result<(), GenerateError> {
    if start >= end {
        return Ok(());
    }
    let first_word = start / ORDINAL_WORD_BITS;
    let last_word = end.saturating_sub(1) / ORDINAL_WORD_BITS;
    for word_index in first_word..=last_word {
        let Some(&mut_word) = ordinals.get(word_index) else { break };
        let mut word = mut_word;
        let base = word_index.saturating_mul(ORDINAL_WORD_BITS);
        if base < start {
            let skip = start.saturating_sub(base);
            word &= u64::MAX.checked_shl(u32::try_from(skip).unwrap_or(64)).unwrap_or(0);
        }
        let limit = end.saturating_sub(base);
        if limit < ORDINAL_WORD_BITS {
            let mask = 1_u64.wrapping_shl(u32::try_from(limit).unwrap_or(0)).saturating_sub(1);
            word &= mask;
        }
        // Bound: clears one set bit per pass, at most 64 passes per word.
        while word != 0 {
            let bit = cast::widen_u32_to_usize(word.trailing_zeros());
            let ordinal = base.saturating_add(bit);
            let index = add(leaves_start, ordinal)?;
            let Ok(tree_index) = u32::try_from(index) else { return Err(GenerateError::Overflow) };
            traversal.advance(tree_index, visit)?;
            word &= word.wrapping_sub(1);
        }
    }
    Ok(())
}

/// Collects all types and variants reached by explicit and implicit extension values into `hits`.
fn collect_extensions(
    metadata: &Metadata<'_>,
    extension: &[u8],
    implicit: &[u8],
    hits: &mut HitSet,
) -> Result<(), GenerateError> {
    let mut explicit_rest = extension;
    let mut implicit_rest = implicit;
    let mut extensions =
        metadata.transaction_extension_cursor().map_err(GenerateError::extensions)?;
    // Bound: visits each transaction extension in the metadata once.
    while let Some(entry) = extensions.next(metadata).map_err(GenerateError::view)? {
        explicit_rest =
            walk::collect_at_depth(metadata, entry.ty, explicit_rest, hits, Depth::ROOT)
                .map_err(GenerateError::walk)?;
        implicit_rest =
            walk::collect_at_depth(metadata, entry.implicit, implicit_rest, hits, Depth::ROOT)
                .map_err(GenerateError::walk)?;
    }
    if !explicit_rest.is_empty() || !implicit_rest.is_empty() {
        return Err(GenerateError::Malformed);
    }
    Ok(())
}

/// Collects the pallet variant, call variant, and field type graphs of an additional call into
/// `hits`.
fn collect_additional_call(
    metadata: &Metadata<'_>,
    runtime_call: TypeId,
    call: CallEncoding,
    hits: &mut HitSet,
) -> Result<(), GenerateError> {
    hits.record_variant(runtime_call, call.pallet_index);
    let TypeDef::Variant(pallets) =
        metadata.resolve_definition(runtime_call).map_err(GenerateError::query)?
    else {
        return Err(GenerateError::Malformed);
    };
    let pallet = pallets.by_index(call.pallet_index).map_err(GenerateError::view)?;
    let field = single_field(&pallet.ok_or(GenerateError::InvalidField)?.fields)?;
    hits.record_variant(field, call.call_index);
    let mut offset = call.next_field_offset;
    for _ in 0..call.field_count {
        let field_type = metadata.next_field_type(&mut offset).map_err(GenerateError::query)?;
        graph::collect_types(metadata, field_type, hits)?;
    }
    Ok(())
}

/// Returns whether a transaction proof includes `item`: the call reaches it, the address or
/// signature type graph does, or an extension value does.
fn transaction_includes(
    metadata: &Metadata<'_>,
    types: ExtrinsicTypes,
    parts: &TransactionParts<'_>,
    item: &MerkleLeaf<'_>,
) -> Result<bool, GenerateError> {
    let target = Target { ty: item.type_id, variant_index: item.variant_index };
    let in_call =
        walk::contains(metadata, types.call, parts.call, target).map_err(GenerateError::walk)?;
    if in_call
        || graph::contains_type(metadata, types.address, item.type_id)?
        || graph::contains_type(metadata, types.signature, item.type_id)?
    {
        return Ok(true);
    }
    extension_includes(metadata, parts.extension, parts.implicit, target)
}

/// Returns whether the second call or its extension values reach `item`.
fn second_call_includes(
    metadata: &Metadata<'_>,
    runtime_call: TypeId,
    second: &CallInput<'_>,
    item: &MerkleLeaf<'_>,
) -> Result<bool, GenerateError> {
    if additional_call_includes(metadata, runtime_call, second.call, item)? {
        return Ok(true);
    }
    let target = Target { ty: item.type_id, variant_index: item.variant_index };
    extension_includes(metadata, second.extension, second.implicit, target)
}

/// Validates that the chain facts' runtime name and token symbol are valid UTF-8, returning the
/// token decimals.
fn validate_digest_info(info: &DigestFields<'_>) -> Result<u8, GenerateError> {
    if str::from_utf8(info.spec_name).is_err() {
        return Err(GenerateError::InvalidSpecName);
    }
    if str::from_utf8(info.token_symbol).is_err() {
        return Err(GenerateError::InvalidTokenSymbol);
    }
    Ok(info.decimals)
}

/// Returns whether an extension or implicit value holds `target`.
fn extension_includes(
    metadata: &Metadata<'_>,
    extension: &[u8],
    implicit: &[u8],
    target: Target,
) -> Result<bool, GenerateError> {
    let mut explicit_rest = extension;
    let mut implicit_rest = implicit;
    let mut extensions =
        metadata.transaction_extension_cursor().map_err(GenerateError::extensions)?;
    // Bound: visits each transaction extension in the metadata once.
    while let Some(entry) = extensions.next(metadata).map_err(GenerateError::view)? {
        let in_explicit;
        (in_explicit, explicit_rest) =
            walk::contains_at_depth(metadata, entry.ty, explicit_rest, Some(target), Depth::ROOT)
                .map_err(GenerateError::walk)?;
        if in_explicit {
            return Ok(true);
        }
        let in_implicit;
        (in_implicit, implicit_rest) = walk::contains_at_depth(
            metadata,
            entry.implicit,
            implicit_rest,
            Some(target),
            Depth::ROOT,
        )
        .map_err(GenerateError::walk)?;
        if in_implicit {
            return Ok(true);
        }
    }
    if !explicit_rest.is_empty() || !implicit_rest.is_empty() {
        return Err(GenerateError::Malformed);
    }
    Ok(false)
}

/// Returns whether the second call reaches `item`: its pallet variant, its call variant, or a
/// type of one of its fields.
fn additional_call_includes(
    metadata: &Metadata<'_>,
    runtime_call: TypeId,
    call: CallEncoding,
    item: &MerkleLeaf<'_>,
) -> Result<bool, GenerateError> {
    if item.type_id == runtime_call && item.variant_index == Some(call.pallet_index) {
        return Ok(true);
    }
    let TypeDef::Variant(pallets) =
        metadata.resolve_definition(runtime_call).map_err(GenerateError::query)?
    else {
        return Err(GenerateError::Malformed);
    };
    let pallet = pallets.by_index(call.pallet_index).map_err(GenerateError::view)?;
    let field = single_field(&pallet.ok_or(GenerateError::InvalidField)?.fields)?;
    if item.type_id == field && item.variant_index == Some(call.call_index) {
        return Ok(true);
    }
    let mut offset = call.next_field_offset;
    for _ in 0..call.field_count {
        let field_type = metadata.next_field_type(&mut offset).map_err(GenerateError::query)?;
        if graph::contains_type(metadata, field_type, item.type_id)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Returns the type of the only field.
fn single_field(fields: &Fields<'_>) -> Result<TypeId, GenerateError> {
    let mut iter = fields.iter();
    let field = iter.next().ok_or(GenerateError::InvalidField)?.map_err(GenerateError::view)?;
    if iter.next().is_some() {
        return Err(GenerateError::InvalidField);
    }
    Ok(field.ty)
}

/// Returns the leaf ordinal at which proof order starts: the first leaf on the level of the
/// last included leaf, when that level holds leaves of both ends.
fn rotation_ordinal(leaf_count: usize, last_included: usize) -> Result<usize, GenerateError> {
    let leaves_start = leaf_count.checked_sub(1).ok_or(GenerateError::MissingLeaf)?;
    let last_index = add(leaves_start, last_included)?;
    let Ok(last) = u32::try_from(last_index) else { return Err(GenerateError::Overflow) };
    let level = merkle::tree_level(last);
    let split = 1_u64.checked_shl(level).and_then(|bit| bit.checked_sub(1));
    let Ok(split) = usize::try_from(split.ok_or(GenerateError::Overflow)?) else {
        return Err(GenerateError::Overflow);
    };
    if split <= leaves_start {
        return Ok(0);
    }
    split.checked_sub(leaves_start).ok_or(GenerateError::ProofGeometryMismatch)
}

/// Writes the chain facts.
fn encode_digest_info(info: &DigestFields<'_>, sink: &mut Sink<'_>) -> Result<(), GenerateError> {
    sink.bytes(&info.spec_version.to_le_bytes())?;
    sink.text(info.spec_name)?;
    sink.bytes(&info.base58_prefix.to_le_bytes())?;
    sink.byte(info.decimals)?;
    sink.text(info.token_symbol)
}

/// Splits `count` bytes off the front of `output`.
fn split(count: usize, output: &mut [u8]) -> Result<(&mut [u8], &mut [u8]), GenerateError> {
    output.split_at_mut_checked(count).ok_or(GenerateError::ProofGeometryMismatch)
}

/// Adds two sizes.
fn add(left: usize, right: usize) -> Result<usize, GenerateError> {
    left.checked_add(right).ok_or(GenerateError::Overflow)
}
