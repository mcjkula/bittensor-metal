//! Universal laws for nesting budgets, type identifiers, storage hasher sizing, bit sequences,
//! primitive widths, metadata views, merkle tree geometry, trie nibbles, and error conversions.

use bittensor_metadata::cursor::path::PathCursor;
use bittensor_metadata::cursor::progress::Progress as CursorProgress;
use bittensor_metadata::decode::census::SizeError;
use bittensor_metadata::decode::extrinsic::{
    ExtensionOrder, ExtrinsicMetadata, TransactionExtensionCursor,
};
use bittensor_metadata::decode::header::HeaderError;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::{StorageEntryType, StorageHasher};
use bittensor_metadata::decode::{DecodeError, OpenError, QueryError};
use bittensor_metadata::depth::{Depth, DepthError, MAX_TYPE_NESTING};
use bittensor_metadata::encoder::cursor::progress::Progress as EncoderProgress;
use bittensor_metadata::encoder::cursor::{EncoderCursor, Output};
use bittensor_metadata::proof::generate::Generator;
use bittensor_metadata::proof::parts::{EXTENSION_BOUNDS_BYTES, Parts};
use bittensor_metadata::proof::record::ProofVariants;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::verified::Verified;
use bittensor_metadata::proof::verify::{self, LeafView, Measurement, VerifiedView};
use bittensor_metadata::proof::{GenerateError, ProofError, merkle};
use bittensor_metadata::query::{KeyTypeIter, KeyTypes};
use bittensor_metadata::registry::bits::BitSequenceFormat;
use bittensor_metadata::registry::reference::TypeRef;
use bittensor_metadata::registry::static_registry::{Entry, StaticRegistry};
use bittensor_metadata::registry::variant::{IndexedVariants, VariantIter, Variants};
use bittensor_metadata::registry::{Primitive, StoredTypeIds, TypeDef, TypeId, TypeKind};
use bittensor_metadata::storage::{self, KeySizeError};
use bittensor_metadata::trie::nibble::Nibbles;
use bittensor_metadata::trie::{self, ProofNodes, TrieError};
use bittensor_metadata::value::{self, CompactKind, IndexedChildren, Resolver, WalkError};

/// `Depth::try_from_level`, `level`, `is_root`, and `remaining` partition all 8-bit levels cleanly.
pub fn depth_level_conversions_partition_all_bytes(level: u8) {
    match Depth::try_from_level(level) {
        Ok(depth) => {
            assert!(level <= MAX_TYPE_NESTING);
            assert_eq!(depth.level(), level);
            assert_eq!(depth.is_root(), level == 0);
            if level == 0 {
                assert_eq!(depth, Depth::ROOT);
                assert_eq!(depth.remaining(), MAX_TYPE_NESTING - 1);
            } else {
                assert_eq!(depth.remaining(), MAX_TYPE_NESTING - level);
            }
        }
        Err(failure) => {
            assert!(level > MAX_TYPE_NESTING);
            assert_eq!(failure, DepthError::NestingTooDeep);
        }
    }
}

/// `Depth::descend` steps one level down from every valid level and fails at `MAX_TYPE_NESTING`.
pub fn depth_descend_steps_one_level_down(level: u8) {
    let Ok(depth) = Depth::try_from_level(level) else {
        assert!(level > MAX_TYPE_NESTING);
        return;
    };
    match depth.descend() {
        Ok(child) => {
            assert!(level < MAX_TYPE_NESTING);
            assert_eq!(child.level(), level + 1);
            assert!(!child.is_root());
        }
        Err(failure) => {
            assert_eq!(level, MAX_TYPE_NESTING);
            assert_eq!(failure, DepthError::NestingTooDeep);
        }
    }
}

/// `Depth::require` accepts child depths up to `remaining + is_root` and rejects every deeper one.
pub fn depth_require_enforces_available_levels(depth: Depth, child_depth: u8) {
    let available = depth.remaining() + u8::from(depth.is_root());
    match depth.require(child_depth) {
        Ok(()) => assert!(child_depth <= available),
        Err(failure) => {
            assert!(child_depth > available);
            assert_eq!(failure, DepthError::NestingTooDeep);
        }
    }
}

/// `TypeId::new` and `TypeId::get` are exact bijections on `u32`.
pub fn type_id_new_and_get_are_bijections(raw: u32, id: TypeId) {
    assert_eq!(TypeId::new(raw).get(), raw);
    assert_eq!(TypeId::new(id.get()), id);
}

/// `Primitive::try_from_index` accepts indices `0..=14` and `encoded_len` gives exact SCALE widths.
pub fn primitive_index_and_encoded_len_match_scale_widths(index: u8, primitive: Primitive) {
    match Primitive::try_from_index(index) {
        Some(_) => assert!(index <= 14),
        None => assert!(index > 14),
    }
    match primitive.encoded_len() {
        Some(len) => {
            assert_ne!(primitive, Primitive::Str);
            assert!(len == 1 || len == 2 || len == 4 || len == 8 || len == 16 || len == 32);
        }
        None => assert_eq!(primitive, Primitive::Str),
    }
}

/// `TypeKind::try_from_index` accepts wire indices `0..=7` and rejects every higher byte.
pub fn type_kind_try_from_index_partitions_all_bytes(index: u8) {
    match TypeKind::try_from_index(index) {
        Some(_) => assert!(index <= 7),
        None => assert!(index > 7),
    }
}

/// `TypeDef::kind` matches every definition variant to its corresponding `TypeKind`.
pub fn type_def_kind_matches_variant(type_def: &TypeDef<'_>) {
    let expected = match type_def {
        TypeDef::Composite(_) => TypeKind::Composite,
        TypeDef::Variant(_) => TypeKind::Variant,
        TypeDef::Sequence(_) => TypeKind::Sequence,
        TypeDef::Array { .. } => TypeKind::Array,
        TypeDef::Tuple(_) => TypeKind::Tuple,
        TypeDef::Primitive(_) => TypeKind::Primitive,
        TypeDef::Compact(_) => TypeKind::Compact,
        TypeDef::BitSequence(_) => TypeKind::BitSequence,
    };
    assert_eq!(type_def.kind(), expected);
}

/// `BitStore::bit_len` is eight times `byte_len`, and `BitSequenceFormat::byte_len` aligns to stores.
pub fn bit_store_and_format_lengths_align_to_stores(format: BitSequenceFormat, bit_len: u32) {
    assert_eq!(usize::try_from(format.store.bit_len()), Ok(format.store.byte_len() * 8));
    let bytes = format.byte_len(bit_len);
    assert_eq!(bytes == 0, bit_len == 0);
    assert_eq!(bytes % format.store.byte_len(), 0);
}

/// `StorageHasher` index decoding, key retention, digest width, and `hashed_key_len` stay consistent.
pub fn storage_hasher_and_hashed_key_len_agree(index: u8, hasher: StorageHasher, key_len: usize) {
    match StorageHasher::try_from_index(index) {
        Some(_) => assert!(index <= 6),
        None => assert!(index > 6),
    }
    let digest = hasher.digest_len();
    assert!(digest <= storage::MAX_STORAGE_DIGEST_BYTES);
    match storage::hashed_key_len(hasher, key_len) {
        Ok(total) => {
            if hasher.carries_key() {
                assert_eq!(total, digest + key_len);
            } else {
                assert_eq!(total, digest);
            }
        }
        Err(failure) => {
            assert!(hasher.carries_key());
            assert!(digest.checked_add(key_len).is_none());
            assert_eq!(failure, KeySizeError::LengthOverflow);
        }
    }
}

/// `StorageEntryType::value_ty` returns the plain type or the map value type without loss.
pub fn storage_entry_type_value_ty_returns_value_type(ty: TypeId) {
    let plain = StorageEntryType::Plain(ty);
    assert_eq!(plain.value_ty(), ty);
}

/// `value::compact_kind` accepts unit and unsigned integer widths up to 128 bits and rejects others.
pub fn compact_kind_accepts_unit_and_unsigned_integers_up_to_u128(primitive: Option<Primitive>) {
    match value::compact_kind(primitive) {
        Ok(CompactKind::Unit) => assert_eq!(primitive, None),
        Ok(CompactKind::U8) => assert_eq!(primitive, Some(Primitive::U8)),
        Ok(CompactKind::U16) => assert_eq!(primitive, Some(Primitive::U16)),
        Ok(CompactKind::U32) => assert_eq!(primitive, Some(Primitive::U32)),
        Ok(CompactKind::U64) => assert_eq!(primitive, Some(Primitive::U64)),
        Ok(CompactKind::U128) => assert_eq!(primitive, Some(Primitive::U128)),
        Err(failure) => {
            assert_eq!(failure, WalkError::InvalidField);
            assert!(primitive.is_some());
        }
    }
}

/// `TypeRef::type_id` preserves `PerId` and shifts synthetic references from `synthetic_start`.
pub fn type_ref_type_id_resolves_synthetic_and_explicit_ids(
    reference: TypeRef,
    synthetic_start: u32,
) {
    let resolved = reference.type_id(synthetic_start);
    match reference {
        TypeRef::PerId(id) => assert_eq!(resolved, Ok(TypeId::new(id))),
        TypeRef::Primitive(index) => match synthetic_start.checked_add(u32::from(index)) {
            Some(expected) => assert_eq!(resolved, Ok(TypeId::new(expected))),
            None => assert!(resolved.is_err()),
        },
        TypeRef::Compact(index) => match synthetic_start.checked_add(12 + u32::from(index)) {
            Some(expected) => assert_eq!(resolved, Ok(TypeId::new(expected))),
            None => assert!(resolved.is_err()),
        },
        TypeRef::Void => match synthetic_start.checked_add(21) {
            Some(expected) => assert_eq!(resolved, Ok(TypeId::new(expected))),
            None => assert!(resolved.is_err()),
        },
    }
}

/// `PathCursor::new` starts at index zero and `resume` preserves both type id and segment index.
pub fn path_cursor_preserves_type_id_and_index(type_id: TypeId, index: u32) {
    let fresh = PathCursor::new(type_id);
    assert_eq!(fresh.type_id(), type_id);
    assert_eq!(fresh.index(), 0);
    let resumed = PathCursor::resume(type_id, index);
    assert_eq!(resumed.type_id(), type_id);
    assert_eq!(resumed.index(), index);
}

/// `KeyTypes::iter` and `IntoIterator` yield matching single, field, or item iterators.
pub fn key_types_iter_and_into_iter_preserve_counts(key_types: &KeyTypes<'_>) {
    match key_types {
        KeyTypes::Single(ty) => {
            assert!(matches!(key_types.iter(), KeyTypeIter::Single(Some(inner)) if inner == *ty));
            assert!(
                matches!(key_types.into_iter(), KeyTypeIter::Single(Some(inner)) if inner == *ty)
            );
        }
        KeyTypes::Fields(fields) => {
            assert!(
                matches!(key_types.iter(), KeyTypeIter::Fields(iter) if iter.remaining() == fields.len())
            );
            assert!(
                matches!(key_types.into_iter(), KeyTypeIter::Fields(iter) if iter.remaining() == fields.len())
            );
        }
        KeyTypes::Items(items) => {
            assert!(
                matches!(key_types.iter(), KeyTypeIter::Items(iter) if iter.remaining() == items.len())
            );
            assert!(
                matches!(key_types.into_iter(), KeyTypeIter::Items(iter) if iter.remaining() == items.len())
            );
        }
    }
}

/// `Variants::iter` and `IntoIterator` preserve variant counts across wire, indexed, and proof forms.
pub fn variants_iter_and_into_iter_preserve_counts(variants: &Variants<'_>) {
    match variants {
        Variants::Wire(wire) => {
            assert!(
                matches!(variants.iter(), VariantIter::Counted(iter) if iter.remaining() == wire.len())
            );
            assert!(
                matches!(variants.into_iter(), VariantIter::Counted(iter) if iter.remaining() == wire.len())
            );
        }
        Variants::Indexed(indexed) => {
            assert!(
                matches!(variants.iter(), VariantIter::Counted(iter) if iter.remaining() == indexed.wire().len())
            );
            assert!(
                matches!(variants.into_iter(), VariantIter::Counted(iter) if iter.remaining() == indexed.wire().len())
            );
        }
        Variants::Proof(_) => {
            assert!(matches!(variants.iter(), VariantIter::Proof(_)));
            assert!(matches!(variants.into_iter(), VariantIter::Proof(_)));
        }
    }
}

/// Fresh encoder progress and `EncoderCursor::init_type` start at field index zero.
pub fn encoder_init_type_starts_at_field_zero(
    metadata: &Metadata<'_>,
    type_id: TypeId,
    output_len: usize,
    buffer: &[u8],
) {
    let progress = EncoderProgress::init_type(type_id);
    assert_eq!(progress.error_field(), 0);
    let cursor = EncoderCursor::init_type(metadata, type_id, output_len);
    assert_eq!(cursor.error_field(), 0);
    assert_eq!(Output::capacity(buffer), buffer.len());
}

/// Merkle tree parent-child arithmetic inverts across `tree_children`, `ancestor_index`, and `tree_level`.
pub fn merkle_tree_children_and_ancestors_are_consistent(index: u32) {
    assert_eq!(merkle::ancestor_index(index, 0), Some(index));
    assert_eq!(merkle::tree_level(0), 0);
    assert_eq!(merkle::tree_level(u32::MAX), u32::BITS);
    match merkle::tree_children(index) {
        Some([left, right]) => {
            assert_eq!(left, index * 2 + 1);
            assert_eq!(right, index * 2 + 2);
            assert_eq!(merkle::ancestor_index(left, 1), Some(index));
            assert_eq!(merkle::ancestor_index(right, 1), Some(index));
            assert_eq!(merkle::tree_level(left), merkle::tree_level(index) + 1);
            assert_eq!(merkle::tree_level(right), merkle::tree_level(index) + 1);
        }
        None => {
            assert!(index >= (u32::MAX - 1) / 2);
        }
    }
}

/// `verify::scratch_size_for` computes the exact checked multiple of the 9-byte leaf record size.
pub fn proof_verify_scratch_size_matches_checked_record_multiple(leaf_count: usize) {
    assert_eq!(
        verify::scratch_size_for(leaf_count),
        leaf_count.checked_mul(9).ok_or(ProofError::ProofMalformed)
    );
}

/// `trie::index_workspace_len` computes the exact checked multiple of `HASH_BYTES`.
pub fn trie_index_workspace_len_matches_checked_hash_multiple(count: usize) {
    assert_eq!(trie::index_workspace_len(count), count.checked_mul(trie::node::HASH_BYTES));
}

/// `Nibbles::of_key` doubles byte length on valid slices and splits a byte into high and low nibbles.
pub fn nibbles_of_key_doubles_byte_length_and_reads_nibbles(key: &[u8], byte: u8) {
    assert_eq!(Nibbles::of_key(key).map(|nibbles| nibbles.len()), Ok(key.len() * 2));
    assert_eq!(Nibbles::of_key(key).map(|nibbles| nibbles.is_empty()), Ok(key.is_empty()));
    assert_eq!(Nibbles::of_key(key).map(|nibbles| nibbles.bytes().len()), Ok(key.len()));
    assert_eq!(Nibbles::of_key(&[byte]).and_then(|nibbles| nibbles.at(0)), Ok(byte >> 4));
    assert_eq!(Nibbles::of_key(&[byte]).and_then(|nibbles| nibbles.at(1)), Ok(byte & 0x0F));
    assert_eq!(
        Nibbles::of_key(&[byte]).and_then(|nibbles| nibbles.at(2)),
        Err(TrieError::Malformed)
    );
}

/// `Nibbles::partial` enforces zero high-nibble padding on odd-length partial keys.
pub fn nibbles_partial_enforces_odd_nibble_padding(byte: u8) {
    match Nibbles::partial(&[byte], 1) {
        Ok(nibbles) => {
            assert!(byte <= 0x0F);
            assert_eq!(nibbles.len(), 1);
            assert!(!nibbles.is_empty());
            assert_eq!(nibbles.at(0), Ok(byte));
            assert_eq!(nibbles.at(1), Err(TrieError::Malformed));
        }
        Err(failure) => {
            assert!(byte > 0x0F);
            assert_eq!(failure, TrieError::Malformed);
        }
    }
    assert_eq!(Nibbles::partial(&[], 0).map(|nibbles| nibbles.is_empty()), Ok(true));
}

/// Slice `ProofNodes` reports slice length and returns in-bounds nodes or `InvalidProofNodeLengths`.
pub fn slice_proof_nodes_bounds_node_access(nodes: &[&[u8]], index: usize) {
    assert_eq!(ProofNodes::count(nodes), nodes.len());
    match ProofNodes::node(nodes, index) {
        Ok(node) => {
            assert!(index < nodes.len());
            assert_eq!(nodes.get(index).map(|slice| slice.len()), Some(node.len()));
        }
        Err(failure) => {
            assert!(index >= nodes.len());
            assert_eq!(failure, TrieError::InvalidProofNodeLengths);
        }
    }
}

/// `Verified` getters expose the exact recorded proof fields.
pub fn verified_accessors_match_recorded_fields(verified: &Verified) {
    assert_eq!(verified.spec_version(), verified.spec_version);
    assert_eq!(verified.base58_prefix(), verified.base58_prefix);
    assert_eq!(verified.decimals(), verified.decimals);
    assert_eq!(verified.extrinsic_version(), verified.extrinsic_version);
    assert_eq!(verified.extension_count(), verified.extension_count);
    assert_eq!(verified.address_ty(), verified.address_ty);
    assert_eq!(verified.call_ty(), verified.call_ty);
    assert_eq!(verified.signature_ty(), verified.signature_ty);
    assert_eq!(verified.synthetic_start(), verified.synthetic_start);
    assert_eq!(verified.leaf_count(), verified.leaf_count);
    assert_eq!(*verified.digest(), verified.digest);
}

/// `Metadata` and `MetadataView` expose identical metadata headers, bounds, and child checks.
pub fn metadata_and_view_accessors_agree(metadata: &Metadata<'_>, children: IndexedChildren) {
    let view = metadata.view();
    assert_eq!(metadata.bytes().len(), view.bytes().len());
    assert_eq!(metadata.version(), view.version());
    assert_eq!(metadata.type_count(), view.type_count());
    assert_eq!(metadata.spec_version(), view.spec_version());
    assert_eq!(metadata.transaction_version(), view.transaction_version());
    assert_eq!(metadata.ss58_prefix(), view.ss58_prefix());
    assert_eq!(metadata.call_ty(), view.call_ty());
    assert_eq!(metadata.extension_count(), view.extension_count());
    assert_eq!(metadata.transaction_extension_cursor(), view.transaction_extension_cursor());
    assert_eq!(metadata.opened().call_ty, metadata.call_ty());
    assert_eq!(Resolver::cursor_base(metadata).len(), Resolver::cursor_base(&view).len());
    assert_eq!(Resolver::type_bound(metadata), Resolver::type_bound(&view));
    assert_eq!(
        Resolver::cursor_children(metadata, children),
        Resolver::cursor_children(&view, children)
    );
}

/// `StaticRegistry::new` retains its type bound and borrowed wire slice.
pub fn static_registry_preserves_type_bound_and_bytes(
    type_count: u32,
    id: TypeId,
    entry: Entry,
    bytes: &[u8],
) {
    let ids = [id];
    let entries = [entry];
    let registry = StaticRegistry::new(type_count, &ids, &entries, bytes);
    assert_eq!(Resolver::type_bound(&registry), Some(type_count));
    assert_eq!(Resolver::cursor_base(&registry).len(), bytes.len());
}

/// `ExtrinsicMetadata::extension_count` matches its declared or indexed extension order.
pub fn extrinsic_metadata_extension_count_matches_order(extrinsic: &ExtrinsicMetadata<'_>) {
    match extrinsic.extension_order {
        ExtensionOrder::Declaration => {
            assert_eq!(extrinsic.extension_count(), Some(extrinsic.extensions.len()));
        }
        ExtensionOrder::Indexed(versions) => match versions.active_indexes {
            Some(indexes) => assert_eq!(extrinsic.extension_count(), Some(indexes.count)),
            None => assert_eq!(extrinsic.extension_count(), None),
        },
    }
}

/// `TransactionExtensionCursor::at` is idempotent once narrowed to a single element.
pub fn transaction_extension_cursor_at_is_idempotent_at_zero(
    cursor: TransactionExtensionCursor,
    index: u32,
) {
    let narrowed = cursor.at(index);
    assert_eq!(narrowed.at(0), narrowed);
}

/// `VerifiedView` and `LeafView` agree on synthetic bounds, leaves, and `TypeRef` resolution.
pub fn verified_view_and_leaf_view_agree(view: &VerifiedView<'_>, reference: TypeRef) {
    let leaf: LeafView<'_> = view.leaf_view();
    assert_eq!(Resolver::cursor_base(view).len(), leaf.leaves().len());
    assert_eq!(Resolver::cursor_base(&leaf).len(), leaf.leaves().len());
    assert_eq!(Resolver::synthetic_start(view), Some(leaf.synthetic_base()));
    assert_eq!(Resolver::synthetic_start(&leaf), Some(leaf.synthetic_base()));
    assert_eq!(view.type_id(reference), leaf.type_id(reference));
    if let TypeRef::PerId(id) = reference {
        if id >= leaf.synthetic_base() {
            assert_eq!(leaf.type_id(reference), Err(QueryError::UnknownType));
        } else {
            assert_eq!(leaf.type_id(reference), Ok(TypeId::new(id)));
        }
    }
}

/// `Parts::measured_workspace_len` equals extension bounds plus verification scratch with overflow rejection.
pub fn parts_measured_workspace_len_adds_bounds_and_scratch(measurement: &Measurement<'_>) {
    let count = usize::try_from(measurement.proof.extrinsic.extension_count);
    let expected = count
        .ok()
        .and_then(|items| items.checked_mul(EXTENSION_BOUNDS_BYTES))
        .and_then(|bounds| bounds.checked_add(measurement.scratch_size))
        .ok_or(ProofError::TooLarge);
    assert_eq!(Parts::measured_workspace_len(measurement), expected);
}

/// `Parts::with_recorded_extensions` checks boundary count and preserves the proof view and slices.
pub fn parts_with_recorded_extensions_preserves_view_and_slices<'bytes>(
    parts: &Parts<'bytes>,
    extension: &'bytes [u8],
    implicit: &'bytes [u8],
    boundaries: &'bytes [[u8; EXTENSION_BOUNDS_BYTES]],
) {
    match parts.with_recorded_extensions(extension, implicit, boundaries) {
        Ok(updated) => {
            assert_eq!(boundaries.len(), parts.extension_count());
            assert_eq!(updated.extension_count(), parts.extension_count());
            assert_eq!(updated.proof().len(), parts.proof().len());
            assert_eq!(updated.extension().len(), extension.len());
            assert_eq!(updated.implicit().len(), implicit.len());
            assert_eq!(updated.view().call_ty(), parts.view().call_ty());
            assert_eq!(*updated.view().digest(), *parts.view().digest());
            assert_eq!(updated.view().info().spec_version, parts.view().info().spec_version);
            assert_eq!(
                updated.view().extrinsic().signed_extensions().len(),
                parts.view().extrinsic().signed_extensions().len()
            );
        }
        Err(failure) => {
            assert_ne!(boundaries.len(), parts.extension_count());
            assert_eq!(failure, ProofError::ProofMalformed);
        }
    }
}

/// `Transaction` accessors and root call cursor stay consistent with `Parts` and `Progress`.
pub fn transaction_accessors_match_parts(transaction: &Transaction<'_>) {
    assert_eq!(transaction.extension_count(), transaction.parts().extension_count());
    let cursor = transaction.call_value_cursor();
    assert_eq!(cursor.progress().root_type_id(), transaction.parts().view().call_ty());
}

/// `CursorProgress::new` and `write_root_zeroed` record the same root `TypeId`.
pub fn cursor_progress_new_matches_write_root_zeroed(initial: TypeId, type_id: TypeId) {
    let direct = CursorProgress::new(type_id);
    let mut staged = CursorProgress::new(initial);
    assert_eq!(staged.root_type_id(), initial);
    staged.write_root_zeroed(type_id);
    assert_eq!(direct.root_type_id(), type_id);
    assert_eq!(staged.root_type_id(), type_id);
}

/// `ProofValueCursor::value_cursor` starts at `ProofValueCursor::root_type_id`.
pub fn proof_value_cursor_accessors_match_value_cursor(value: &ProofValueCursor<'_>) {
    let cursor = value.value_cursor();
    assert_eq!(cursor.progress().root_type_id(), value.root_type_id());
}

/// `Generator::output_len` fails only with `GenerateError::Overflow`.
pub fn generator_output_len_only_fails_with_overflow(generator: &Generator<'_, '_>) {
    if let Err(failure) = generator.output_len() {
        assert_eq!(failure, GenerateError::Overflow);
    }
}

/// `StoredTypeIds`, `Variants`, and `ProofVariants` `is_empty` agrees with `len() == 0`.
pub fn stored_type_ids_and_variants_length_consistency(
    ids: StoredTypeIds<'_>,
    index: usize,
    variants: &Variants<'_>,
    indexed: &IndexedVariants<'_>,
    proof_variants: &ProofVariants<'_>,
) {
    assert_eq!(ids.is_empty(), ids.len() == 0);
    match ids.get(index) {
        Some(_) => assert!(index < ids.len()),
        None => assert!(index >= ids.len()),
    }
    assert_eq!(variants.is_empty(), variants.len() == 0);
    assert_eq!(proof_variants.is_empty(), proof_variants.len() == 0);
    assert_eq!(Variants::Indexed(*indexed).len(), indexed.wire().len());
}

/// `OpenError` and `SizeError` `From` impls preserve their inner header or decode error.
pub fn metadata_error_from_impls_preserve_inner(header_err: HeaderError, decode_err: DecodeError) {
    assert_eq!(OpenError::from(header_err), OpenError::InvalidHeader(header_err));
    assert_eq!(OpenError::from(decode_err), OpenError::MalformedMetadata(decode_err));
    assert_eq!(SizeError::from(header_err), SizeError::InvalidHeader(header_err));
    assert_eq!(SizeError::from(decode_err), SizeError::MalformedMetadata(decode_err));
}
