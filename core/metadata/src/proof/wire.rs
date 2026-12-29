//! The RFC-0078 proof wire: the included leaves, their tree indexes, the sibling hashes, the
//! extrinsic metadata and the chain facts the digest commits to.

use crate::cast;
use crate::decode::QueryError;
use crate::proof::synthetic;
use crate::registry::bits::BitOrder;
use crate::registry::field::{self, Fields, ProofField};
use crate::registry::path::Path;
use crate::registry::reference::{self, TypeRef};
use crate::registry::sequence::{Counted, Element};
use crate::registry::wire::{self, ViewError};
use crate::registry::{TypeDef, TypeForm, TypeId, TypeIds};

/// Bytes of a tree index.
const INDEX_BYTES: usize = 4;

/// Bytes of a tree node.
pub(crate) const NODE_BYTES: usize = 32;

/// Wire index of a composite definition.
pub(crate) const COMPOSITE: u8 = 0;

/// Wire index of an enumeration definition.
pub(crate) const ENUMERATION: u8 = 1;

/// Wire index of a sequence definition.
pub(crate) const SEQUENCE: u8 = 2;

/// Wire index of an array definition.
pub(crate) const ARRAY: u8 = 3;

/// Wire index of a tuple definition.
pub(crate) const TUPLE: u8 = 4;

/// Wire index of a bit-sequence definition.
pub(crate) const BIT_SEQUENCE: u8 = 5;

/// Byte of the `Msb0` bit order.
pub(crate) const MSB0: u8 = 0;

/// Byte of the `Lsb0` bit order.
pub(crate) const LSB0: u8 = 1;

/// Bytes of a little-endian `u16`.
const HALF_WORD_BYTES: usize = 2;

/// The fields of a proof leaf, read in place.
pub type ProofFields<'bytes> = Counted<'bytes, ProofField<'bytes>>;

/// The type references of a proof tuple, read in place.
pub type TypeRefs<'bytes> = Counted<'bytes, TypeRef>;

/// The leaves of a proof, read in place.
pub type Leaves<'bytes> = Counted<'bytes, LookupEntry<'bytes>>;

/// The transaction extensions of a proof's extrinsic metadata, read in place.
pub type SignedExtensions<'bytes> = Counted<'bytes, SignedExtension<'bytes>>;

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One variant of an enumeration leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Enumeration<'bytes> {
    /// Name of the variant.
    pub name: &'bytes [u8],
    /// Fields of the variant.
    pub fields: ProofFields<'bytes>,
    /// Index of the variant.
    pub index: u32,
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// The definition a proof leaf carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofTypeDef<'bytes> {
    /// A composite.
    Composite(ProofFields<'bytes>),
    /// One variant of an enum.
    Enumeration(Enumeration<'bytes>),
    /// A sequence of the referenced type.
    Sequence(TypeRef),
    /// An array of `len` values of the referenced type.
    Array {
        /// Number of elements.
        len: u32,
        /// Element type.
        ty: TypeRef,
    },
    /// A tuple.
    Tuple(TypeRefs<'bytes>),
    /// A bit sequence.
    BitSequence {
        /// Bytes of the store.
        num_bytes: u8,
        /// Order of the bits.
        order: BitOrder,
    },
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One leaf of a proof: a type, or one variant of an enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookupEntry<'bytes> {
    /// Path of the type.
    pub path: Path<'bytes>,
    /// Definition of the type, or the variant.
    pub type_def: ProofTypeDef<'bytes>,
    /// Id of the type among the types an extrinsic reaches.
    pub type_id: u32,
    /// The encoded leaf.
    pub encoded: &'bytes [u8],
}

impl<'bytes> Element<'bytes> for LookupEntry<'bytes> {
    type Context = ();
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: ()) -> Result<(Self, &'bytes [u8]), ViewError> {
        let () = context;
        let (path, rest) = Path::decode(input, ())?;
        let (type_def, rest) = decode_type_def(rest)?;
        let (type_id, rest) = wire::compact_u32(rest)?;
        let encoded = input.get(..wire::consumed(input, rest)).ok_or(ViewError::Malformed)?;
        Ok((Self { path, type_def, type_id, encoded }, rest))
    }
}

impl<'bytes> Element<'bytes> for ProofField<'bytes> {
    type Context = ();
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- decodes SCALE boolean via foreign bittensor_scale function
    fn decode(input: &'bytes [u8], context: ()) -> Result<(Self, &'bytes [u8]), ViewError> {
        let () = context;
        field::decode_proof_reference(input)
    }
}

impl Element<'_> for TypeRef {
    type Context = ();
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &[u8], context: ()) -> Result<(Self, &[u8]), ViewError> {
        let () = context;
        reference::decode(input)
    }
}

/// One transaction extension of the proof's extrinsic metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedExtension<'bytes> {
    /// Identifier of the extension.
    pub identifier: &'bytes [u8],
    /// Type of the value the extrinsic carries.
    pub included_in_extrinsic: TypeRef,
    /// Type of the value only the signed payload carries.
    pub included_in_signed_data: TypeRef,
}

impl<'bytes> Element<'bytes> for SignedExtension<'bytes> {
    type Context = ();
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: ()) -> Result<(Self, &'bytes [u8]), ViewError> {
        let () = context;
        let (identifier, rest) = wire::text(input)?;
        let (included_in_extrinsic, rest) = reference::decode(rest)?;
        let (included_in_signed_data, rest) = reference::decode(rest)?;
        Ok((Self { identifier, included_in_extrinsic, included_in_signed_data }, rest))
    }
}

/// The extrinsic metadata of a proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtrinsicMetadata<'bytes> {
    /// Extrinsic version.
    pub version: u8,
    /// Type of the address.
    pub address_ty: TypeRef,
    /// Type of the call.
    pub call_ty: TypeRef,
    /// Type of the signature.
    pub signature_ty: TypeRef,
    /// Number of transaction extensions.
    pub extension_count: u32,
    /// The encoded transaction extensions, in order.
    pub extensions: &'bytes [u8],
}

impl<'bytes> ExtrinsicMetadata<'bytes> {
    /// Returns the transaction extensions, in order.
    pub const fn signed_extensions(&self) -> SignedExtensions<'bytes> {
        SignedExtensions::from_parts(self.extension_count, self.extensions, ())
    }
}

/// The chain facts the metadata digest commits to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigestFields<'bytes> {
    /// Runtime version.
    pub spec_version: u32,
    /// Runtime name.
    pub spec_name: &'bytes [u8],
    /// SS58 address prefix.
    pub base58_prefix: u16,
    /// Decimals of the native token.
    pub decimals: u8,
    /// Symbol of the native token.
    pub token_symbol: &'bytes [u8],
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// A decoded proof.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof<'bytes> {
    /// The included leaves, in proof order.
    pub leaves: Leaves<'bytes>,
    /// The tree index of each leaf.
    pub leaf_indices: &'bytes [[u8; INDEX_BYTES]],
    /// The sibling hashes the root needs, in walk order.
    pub nodes: &'bytes [[u8; NODE_BYTES]],
    /// The extrinsic metadata.
    pub extrinsic: ExtrinsicMetadata<'bytes>,
    /// The encoded extrinsic metadata.
    pub extrinsic_encoded: &'bytes [u8],
    /// The chain facts.
    pub info: DigestFields<'bytes>,
}

impl Proof<'_> {
    /// Placeholder proof for in-place decoding by [`decode_into`].
    pub const EMPTY: Self = Self {
        leaves: Leaves::from_parts(0, &[], ()),
        leaf_indices: &[],
        nodes: &[],
        extrinsic: ExtrinsicMetadata {
            version: 0,
            address_ty: TypeRef::PerId(0),
            call_ty: TypeRef::PerId(0),
            signature_ty: TypeRef::PerId(0),
            extension_count: 0,
            extensions: &[],
        },
        extrinsic_encoded: &[],
        info: DigestFields {
            spec_version: 0,
            spec_name: &[],
            base58_prefix: 0,
            decimals: 0,
            token_symbol: &[],
        },
    };

    /// Returns the tree index of the leaf at `position`.
    pub(crate) fn leaf_index(&self, position: usize) -> Option<u32> {
        self.leaf_indices.get(position).map(|&index| u32::from_le_bytes(index))
    }
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes a proof directly into `output`, returning its leaf count.
pub fn decode_into<'bytes>(
    bytes: &'bytes [u8],
    output: &mut Proof<'bytes>,
) -> Result<u32, ViewError> {
    let (leaves, rest) = skip_leaves(bytes)?;
    let (leaf_indices, rest) = fixed_items::<INDEX_BYTES>(rest)?;
    let (nodes, extrinsic_start) = fixed_items::<NODE_BYTES>(rest)?;
    let (extrinsic, facts) = decode_extrinsic(extrinsic_start)?;
    let extrinsic_encoded = extrinsic_start
        .get(..wire::consumed(extrinsic_start, facts))
        .ok_or(ViewError::Malformed)?;
    let info = digest_fields(facts)?;
    let leaf_count = leaves.len();
    output.leaves = leaves;
    output.leaf_indices = leaf_indices;
    output.nodes = nodes;
    output.extrinsic = extrinsic;
    output.extrinsic_encoded = extrinsic_encoded;
    output.info = info;
    Ok(leaf_count)
}

/// Validates and skips the counted proof leaves at the front of `input` without staging a
/// [`LookupEntry`] on the stack.
fn skip_leaves(input: &[u8]) -> Result<(Leaves<'_>, &[u8]), ViewError> {
    let (count, start) = wire::length(input)?;
    let mut rest = start;
    for _ in 0..count {
        rest = skip_leaf(rest)?;
    }
    let slice = start.get(..wire::consumed(start, rest)).ok_or(ViewError::Malformed)?;
    Ok((Leaves::from_parts(count, slice, ()), rest))
}

/// Validates and skips one proof leaf.
fn skip_leaf(input: &[u8]) -> Result<&[u8], ViewError> {
    let rest = wire::skip_strings(input)?;
    let rest = skip_type_def(rest)?;
    let (_, rest) = wire::compact_u32(rest)?;
    Ok(rest)
}

/// Validates and skips one proof leaf definition.
fn skip_type_def(input: &[u8]) -> Result<&[u8], ViewError> {
    let (tag, rest) = wire::byte(input)?;
    match tag {
        COMPOSITE => skip_proof_fields(rest),
        ENUMERATION => {
            let (_, rest) = wire::text(rest)?;
            let rest = skip_proof_fields(rest)?;
            let (_, rest) = wire::compact_u32(rest)?;
            Ok(rest)
        }
        SEQUENCE => Ok(reference::decode(rest)?.1),
        ARRAY => {
            let (_, rest) = wire::word(rest)?;
            Ok(reference::decode(rest)?.1)
        }
        TUPLE => {
            let (count, mut rest) = wire::length(rest)?;
            for _ in 0..count {
                (_, rest) = reference::decode(rest)?;
            }
            Ok(rest)
        }
        BIT_SEQUENCE => {
            let (_, rest) = wire::byte(rest)?;
            let (order, rest) = wire::byte(rest)?;
            if order != MSB0 && order != LSB0 {
                return Err(ViewError::Malformed);
            }
            Ok(rest)
        }
        _ => Err(ViewError::Malformed),
    }
}

/// Validates and skips a counted run of proof fields.
fn skip_proof_fields(input: &[u8]) -> Result<&[u8], ViewError> {
    let (count, mut rest) = wire::length(input)?;
    for _ in 0..count {
        rest = skip_optional_text(rest)?;
        (_, rest) = reference::decode(rest)?;
        rest = skip_optional_text(rest)?;
    }
    Ok(rest)
}

/// Validates and skips an optional UTF-8 string.
fn skip_optional_text(input: &[u8]) -> Result<&[u8], ViewError> {
    let (present, rest) = wire::boolean(input)?;
    if !present {
        return Ok(rest);
    }
    let (_, rest) = wire::text(rest)?;
    Ok(rest)
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes a proof; every byte belongs to it.
pub fn decode(bytes: &[u8]) -> Result<Proof<'_>, ViewError> {
    let mut proof = Proof::EMPTY;
    let _: u32 = decode_into(bytes, &mut proof)?;
    Ok(proof)
}

/// Decodes the chain facts that end a proof; every byte of `input` belongs to them.
pub(crate) fn digest_fields(input: &[u8]) -> Result<DigestFields<'_>, ViewError> {
    let (spec_version, after_version) = wire::word(input)?;
    let (spec_name, after_name) = wire::text(after_version)?;
    let (base58_prefix, after_prefix) = half_word(after_name)?;
    let (decimals, after_decimals) = wire::byte(after_prefix)?;
    let (token_symbol, trailing) = wire::text(after_decimals)?;
    if !trailing.is_empty() {
        return Err(ViewError::Malformed);
    }
    Ok(DigestFields { spec_version, spec_name, base58_prefix, decimals, token_symbol })
}

/// Decodes the leaf whose encoding starts at `offset` of `leaves`.
pub(crate) fn entry_at(leaves: &[u8], offset: usize) -> Result<LookupEntry<'_>, ViewError> {
    let input = leaves.get(offset..).filter(|rest| !rest.is_empty()).ok_or(ViewError::Malformed)?;
    Ok(LookupEntry::decode(input, ())?.0)
}

/// The minimum decoded shape of a proof leaf needed to compute zero-size depth and `mode`
/// presence without re-validating path or field UTF-8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZeroLeaf<'bytes> {
    /// A composite: its field count and encoded fields starting after the count.
    Composite {
        /// Number of fields.
        count: u32,
        /// Encoded fields after the count.
        fields: &'bytes [u8],
    },
    /// A tuple: its item count and encoded type references starting after the count.
    Tuple {
        /// Number of items.
        count: u32,
        /// Encoded type references after the count.
        items: &'bytes [u8],
    },
    /// An array of `len` elements of `ty`.
    Array {
        /// Number of elements.
        len: u32,
        /// Element type reference.
        ty: TypeRef,
    },
    /// An enum, sequence or bit sequence, which never encodes in zero bytes.
    NonZero,
}

/// Skips an already-validated path at the front of `input` without re-running UTF-8 checks.
#[inline]
fn skip_path_unchecked(input: &[u8]) -> Result<&[u8], ViewError> {
    let (segment_count, mut rest) = wire::length(input)?;
    for _ in 0..segment_count {
        let (_, after) = wire::bytes(rest)?;
        rest = after;
    }
    Ok(rest)
}

/// Decodes the leaf at `offset` of `leaves`, checks its type id equals `expected_id`, and returns
/// its [`TypeDef`] directly without staging a [`ProofTypeDef`]. Returns `Ok(None)` when the leaf
/// is an enumeration whose variant table is built from the sorted leaf records.
pub(crate) fn resolve_leaf_type_def(
    leaves: &[u8],
    offset: usize,
    expected_id: u32,
    synthetic_start: u32,
) -> Result<Option<TypeDef<'_>>, QueryError> {
    let input =
        leaves.get(offset..).filter(|rest| !rest.is_empty()).ok_or(QueryError::Malformed)?;
    let rest = skip_path_unchecked(input).map_err(synthetic::query_malformed)?;
    let (tag, rest) = wire::byte(rest).map_err(synthetic::query_malformed)?;
    let form = TypeForm::Proof(synthetic_start);
    match tag {
        COMPOSITE => {
            let (fields, rest) =
                decode_proof_fields_unchecked(rest).map_err(synthetic::query_malformed)?;
            let _: u32 = expect_entry_id(rest, expected_id)?;
            Ok(Some(TypeDef::Composite(Fields::from_parts(fields.len(), fields.bytes(), form))))
        }
        ENUMERATION => {
            let (_, rest) = wire::bytes(rest).map_err(synthetic::query_malformed)?;
            let (count, rest) = wire::length(rest).map_err(synthetic::query_malformed)?;
            let rest =
                skip_proof_fields_unchecked(rest, count).map_err(synthetic::query_malformed)?;
            let (_, rest) = wire::compact_u32(rest).map_err(synthetic::query_malformed)?;
            let _: u32 = expect_entry_id(rest, expected_id)?;
            Ok(None)
        }
        SEQUENCE => {
            let (ty, rest) = reference::decode(rest).map_err(synthetic::query_malformed)?;
            let _: u32 = expect_entry_id(rest, expected_id)?;
            Ok(Some(TypeDef::Sequence(resolve_type_ref(ty, synthetic_start)?)))
        }
        ARRAY => {
            let (len, rest) = wire::word(rest).map_err(synthetic::query_malformed)?;
            let (ty, rest) = reference::decode(rest).map_err(synthetic::query_malformed)?;
            let _: u32 = expect_entry_id(rest, expected_id)?;
            Ok(Some(TypeDef::Array { len, ty: resolve_type_ref(ty, synthetic_start)? }))
        }
        TUPLE => {
            let (items, rest) =
                decode_type_refs_unchecked(rest).map_err(synthetic::query_malformed)?;
            let _: u32 = expect_entry_id(rest, expected_id)?;
            Ok(Some(TypeDef::Tuple(TypeIds::from_parts(items.len(), items.bytes(), form))))
        }
        BIT_SEQUENCE => {
            let (num_bytes, rest) = wire::byte(rest).map_err(synthetic::query_malformed)?;
            let (order, rest) = wire::byte(rest).map_err(synthetic::query_malformed)?;
            let order = decode_bit_order(order).map_err(synthetic::query_malformed)?;
            let _: u32 = expect_entry_id(rest, expected_id)?;
            Ok(Some(TypeDef::BitSequence(synthetic::bit_sequence_def(
                num_bytes,
                order,
                synthetic_start,
            )?)))
        }
        _ => Err(QueryError::Malformed),
    }
}

/// Checks that the compact type id at the front of `rest` matches `expected_id`, returning it.
fn expect_entry_id(rest: &[u8], expected_id: u32) -> Result<u32, QueryError> {
    let (entry_id, _) = wire::compact_u32(rest).map_err(synthetic::query_malformed)?;
    if entry_id != expected_id {
        return Err(QueryError::Malformed);
    }
    Ok(entry_id)
}

/// Resolves a proof type reference to a [`TypeId`] under `synthetic_start`.
fn resolve_type_ref(reference: TypeRef, synthetic_start: u32) -> Result<TypeId, QueryError> {
    if let TypeRef::PerId(id) = reference
        && id >= synthetic_start
    {
        return Err(QueryError::UnknownType);
    }
    reference.type_id(synthetic_start).map_err(synthetic::query_malformed)
}

/// Decodes a counted sequence of proof type references.
fn decode_type_refs_unchecked(input: &[u8]) -> Result<(TypeRefs<'_>, &[u8]), ViewError> {
    let (count, items_start) = wire::length(input)?;
    let mut cursor = items_start;
    for _ in 0..count {
        (_, cursor) = reference::decode(cursor)?;
    }
    let items_bytes =
        items_start.get(..wire::consumed(items_start, cursor)).ok_or(ViewError::Malformed)?;
    Ok((TypeRefs::from_parts(count, items_bytes, ()), cursor))
}

/// Decodes the one-byte RFC-0078 bit order tag.
const fn decode_bit_order(order: u8) -> Result<BitOrder, ViewError> {
    match order {
        MSB0 => Ok(BitOrder::Msb0),
        LSB0 => Ok(BitOrder::Lsb0),
        _ => Err(ViewError::Malformed),
    }
}

/// Decodes only the type id and definition of the leaf starting at `offset` of `leaves`, skipping
/// its already-validated path segments and avoiding redundant UTF-8 re-validation.
pub(crate) fn type_def_at(
    leaves: &[u8],
    offset: usize,
) -> Result<(u32, ProofTypeDef<'_>), ViewError> {
    let input = leaves.get(offset..).filter(|rest| !rest.is_empty()).ok_or(ViewError::Malformed)?;
    let rest = skip_path_unchecked(input)?;
    let (type_def, rest) = decode_type_def_unchecked(rest)?;
    let (type_id, _) = wire::compact_u32(rest)?;
    Ok((type_id, type_def))
}

/// Returns the raw encoded path slice (segment count and bytes) of the leaf at `offset`, without
/// re-validating UTF-8.
pub(crate) fn path_bytes_at(leaves: &[u8], offset: usize) -> Result<&[u8], ViewError> {
    let input = leaves.get(offset..).filter(|rest| !rest.is_empty()).ok_or(ViewError::Malformed)?;
    let after = skip_path_unchecked(input)?;
    input.get(..wire::consumed(input, after)).ok_or(ViewError::Malformed)
}

/// Decodes an enumeration leaf starting at `offset` of `leaves`, skipping its already-validated
/// path segments and avoiding redundant UTF-8 re-validation without staging a [`ProofTypeDef`].
#[inline]
pub(crate) fn enumeration_at(leaves: &[u8], offset: usize) -> Result<Enumeration<'_>, ViewError> {
    let input = leaves.get(offset..).filter(|rest| !rest.is_empty()).ok_or(ViewError::Malformed)?;
    let rest = skip_path_unchecked(input)?;
    let (tag, rest) = wire::byte(rest)?;
    if tag != ENUMERATION {
        return Err(ViewError::Malformed);
    }
    let (name, rest) = wire::bytes(rest)?;
    let (fields, rest) = decode_proof_fields_unchecked(rest)?;
    let (index, _) = wire::compact_u32(rest)?;
    Ok(Enumeration { name, fields, index })
}

/// Returns the variant name of the enumeration leaf at `offset` without re-validating path UTF-8.
pub(crate) fn variant_name_at(leaves: &[u8], offset: usize) -> Result<&[u8], ViewError> {
    let input = leaves.get(offset..).filter(|rest| !rest.is_empty()).ok_or(ViewError::Malformed)?;
    let rest = skip_path_unchecked(input)?;
    let (tag, rest) = wire::byte(rest)?;
    if tag != ENUMERATION {
        return Err(ViewError::Malformed);
    }
    Ok(wire::bytes(rest)?.0)
}

/// Reads the zero-size shape of the leaf at `offset` without re-validating path or field UTF-8.
pub(crate) fn zero_leaf_at(leaves: &[u8], offset: usize) -> Result<ZeroLeaf<'_>, ViewError> {
    let input = leaves.get(offset..).filter(|rest| !rest.is_empty()).ok_or(ViewError::Malformed)?;
    let rest = skip_path_unchecked(input)?;
    let (tag, rest) = wire::byte(rest)?;
    match tag {
        COMPOSITE => {
            let (count, fields) = wire::length(rest)?;
            Ok(ZeroLeaf::Composite { count, fields })
        }
        TUPLE => {
            let (count, items) = wire::length(rest)?;
            Ok(ZeroLeaf::Tuple { count, items })
        }
        ARRAY => {
            let (len, rest) = wire::word(rest)?;
            let (ty, _) = reference::decode(rest)?;
            Ok(ZeroLeaf::Array { len, ty })
        }
        ENUMERATION | SEQUENCE | BIT_SEQUENCE => Ok(ZeroLeaf::NonZero),
        _ => Err(ViewError::Malformed),
    }
}

/// A proof field's optional raw name and type reference decoded without UTF-8 re-validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RawFieldRef<'bytes> {
    /// Raw field name bytes, if named.
    pub name: Option<&'bytes [u8]>,
    /// Field type reference.
    pub ty: TypeRef,
}

/// Decodes one proof field's optional raw name and type reference without re-validating UTF-8.
#[inline]
pub(crate) fn next_field_name_type_unchecked(
    input: &[u8],
) -> Result<(RawFieldRef<'_>, &[u8]), ViewError> {
    let (has_name, rest) = wire::boolean(input)?;
    let (name, rest) = if has_name {
        let (bytes, after) = wire::bytes(rest)?;
        (Some(bytes), after)
    } else {
        (None, rest)
    };
    let (ty, rest) = reference::decode(rest)?;
    let (has_type_name, rest) = wire::boolean(rest)?;
    let rest = if has_type_name { wire::bytes(rest)?.1 } else { rest };
    Ok((RawFieldRef { name, ty }, rest))
}

/// Skips an optional length-prefixed string whose UTF-8 was already validated.
#[inline]
fn skip_optional_bytes_unchecked(input: &[u8]) -> Result<&[u8], ViewError> {
    let (present, rest) = wire::boolean(input)?;
    if !present {
        return Ok(rest);
    }
    Ok(wire::bytes(rest)?.1)
}

/// Skips `count` proof fields whose UTF-8 was already validated when the proof opened.
// reason: keeps the field-skip loop out of `type_def_at` and `ProofVariants::variant` so
// `decode_proof_fields_unchecked` inlines without a 48 B out-of-line frame on Cortex-M33.
#[inline(never)]
fn skip_proof_fields_unchecked(mut rest: &[u8], count: u32) -> Result<&[u8], ViewError> {
    for _ in 0..count {
        rest = skip_optional_bytes_unchecked(rest)?;
        (_, rest) = reference::decode(rest)?;
        rest = skip_optional_bytes_unchecked(rest)?;
    }
    Ok(rest)
}

/// Decodes a counted proof field sequence whose UTF-8 was already verified when the proof opened.
#[inline]
fn decode_proof_fields_unchecked(input: &[u8]) -> Result<(ProofFields<'_>, &[u8]), ViewError> {
    let (count, fields_start) = wire::length(input)?;
    let cursor = skip_proof_fields_unchecked(fields_start, count)?;
    let fields_bytes =
        fields_start.get(..wire::consumed(fields_start, cursor)).ok_or(ViewError::Malformed)?;
    Ok((ProofFields::from_parts(count, fields_bytes, ()), cursor))
}

/// Decodes a leaf definition whose UTF-8 was already verified when the proof opened.
fn decode_type_def_unchecked(input: &[u8]) -> Result<(ProofTypeDef<'_>, &[u8]), ViewError> {
    let (tag, rest) = wire::byte(input)?;
    match tag {
        COMPOSITE => {
            let (fields, rest) = decode_proof_fields_unchecked(rest)?;
            Ok((ProofTypeDef::Composite(fields), rest))
        }
        ENUMERATION => {
            let (name, rest) = wire::bytes(rest)?;
            let (fields, rest) = decode_proof_fields_unchecked(rest)?;
            let (index, rest) = wire::compact_u32(rest)?;
            Ok((ProofTypeDef::Enumeration(Enumeration { name, fields, index }), rest))
        }
        SEQUENCE => {
            let (ty, rest) = reference::decode(rest)?;
            Ok((ProofTypeDef::Sequence(ty), rest))
        }
        ARRAY => {
            let (len, rest) = wire::word(rest)?;
            let (ty, rest) = reference::decode(rest)?;
            Ok((ProofTypeDef::Array { len, ty }, rest))
        }
        TUPLE => {
            let (items, rest) = decode_type_refs_unchecked(rest)?;
            Ok((ProofTypeDef::Tuple(items), rest))
        }
        BIT_SEQUENCE => {
            let (num_bytes, rest) = wire::byte(rest)?;
            let (order, rest) = wire::byte(rest)?;
            Ok((ProofTypeDef::BitSequence { num_bytes, order: decode_bit_order(order)? }, rest))
        }
        _ => Err(ViewError::Malformed),
    }
}

/// Decodes a leaf definition.
pub(crate) fn decode_type_def(input: &[u8]) -> Result<(ProofTypeDef<'_>, &[u8]), ViewError> {
    let (tag, rest) = wire::byte(input)?;
    match tag {
        COMPOSITE => {
            let (fields, rest) = ProofFields::decode(rest, ())?;
            Ok((ProofTypeDef::Composite(fields), rest))
        }
        ENUMERATION => {
            let (name, rest) = wire::text(rest)?;
            let (fields, rest) = ProofFields::decode(rest, ())?;
            let (index, rest) = wire::compact_u32(rest)?;
            Ok((ProofTypeDef::Enumeration(Enumeration { name, fields, index }), rest))
        }
        SEQUENCE => {
            let (ty, rest) = reference::decode(rest)?;
            Ok((ProofTypeDef::Sequence(ty), rest))
        }
        ARRAY => {
            let (len, rest) = wire::word(rest)?;
            let (ty, rest) = reference::decode(rest)?;
            Ok((ProofTypeDef::Array { len, ty }, rest))
        }
        TUPLE => {
            let (items, rest) = TypeRefs::decode(rest, ())?;
            Ok((ProofTypeDef::Tuple(items), rest))
        }
        BIT_SEQUENCE => {
            let (num_bytes, rest) = wire::byte(rest)?;
            let (order, rest) = wire::byte(rest)?;
            let order = match order {
                MSB0 => BitOrder::Msb0,
                LSB0 => BitOrder::Lsb0,
                _ => return Err(ViewError::Malformed),
            };
            Ok((ProofTypeDef::BitSequence { num_bytes, order }, rest))
        }
        _ => Err(ViewError::Malformed),
    }
}

/// Decodes the extrinsic metadata.
fn decode_extrinsic(input: &[u8]) -> Result<(ExtrinsicMetadata<'_>, &[u8]), ViewError> {
    let (version, rest) = wire::byte(input)?;
    let (address_ty, rest) = reference::decode(rest)?;
    let (call_ty, rest) = reference::decode(rest)?;
    let (signature_ty, rest) = reference::decode(rest)?;
    let (extensions, rest) = SignedExtensions::decode(rest, ())?;
    let extension_count = extensions.len();
    let extensions = extensions.bytes();
    let metadata = ExtrinsicMetadata {
        version,
        address_ty,
        call_ty,
        signature_ty,
        extension_count,
        extensions,
    };
    Ok((metadata, rest))
}

/// Decodes a counted run of fixed-width items.
fn fixed_items<const N: usize>(input: &[u8]) -> Result<(&[[u8; N]], &[u8]), ViewError> {
    let (count, rest) = wire::length(input)?;
    let count = cast::widen_u32_to_usize(count);
    let (items, _) = rest.as_chunks::<N>();
    let items = items.get(..count).ok_or(ViewError::Malformed)?;
    let after = rest.get(count.checked_mul(N).ok_or(ViewError::Malformed)?..);
    Ok((items, after.ok_or(ViewError::Malformed)?))
}

/// Decodes a little-endian `u16`.
fn half_word(input: &[u8]) -> Result<(u16, &[u8]), ViewError> {
    let (bytes, rest) = input.split_first_chunk::<HALF_WORD_BYTES>().ok_or(ViewError::Malformed)?;
    Ok((u16::from_le_bytes(*bytes), rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_bit_sequence_definition_is_exact_and_truncation_bounded() {
        let encoded = [5_u8, 8, 1];
        let expected = ProofTypeDef::BitSequence { num_bytes: 8, order: BitOrder::Lsb0 };
        assert_eq!(decode_type_def(&encoded), Ok((expected, &[][..])));
        for len in 0..encoded.len() {
            assert_eq!(decode_type_def(&encoded[..len]), Err(ViewError::Malformed));
        }
        assert_eq!(decode_type_def(&[5, 1, 2]), Err(ViewError::Malformed));
    }

    #[test]
    fn proof_wire_counts_fail_closed() {
        let mut exact_34 = [0_u8; 34];
        exact_34[0] = 0x88;
        assert_eq!(decode(&exact_34), Err(ViewError::Malformed));
        assert_eq!(decode(&[0x03, 0xFF, 0xFF, 0xFF, 0xFF]), Err(ViewError::Malformed));
    }
}
