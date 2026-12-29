//! Verification of an RFC-0078 proof: the leaves and sibling hashes rebuild the tree root, the
//! digest follows from it, and the leaves become a registry that values are read against.

use bittensor_crypto::hash;

use crate::cast;
use crate::decode::encoding::ByteSliceRef;
use crate::decode::{FixedSizeError, QueryError};
use crate::depth::{self, Depth};
use crate::proof::merkle::{self, DigestInput};
use crate::proof::record::{self, LeafRecord, ProofVariants};
use crate::proof::verified::{ProofSpan, Verified};
use crate::proof::wire::{
    self, DigestFields, ExtrinsicMetadata, LookupEntry, Proof, ProofFields, ProofTypeDef,
    SignedExtensions, ZeroLeaf,
};
use crate::proof::{self, ProofError, root, synthetic};
use crate::registry::field::Fields;
use crate::registry::path::Path;
use crate::registry::reference::{self, TypeRef};
use crate::registry::variant::Variants;
use crate::registry::{self, PortableType, Primitive, TypeDef, TypeForm, TypeId, TypeIds, name};
use crate::value::Resolver;

/// Temporary sentinel stored in the zero-depth byte while [`initialize_zero_depths`] runs to mark
/// leaves proven not to encode in zero bytes; cleared back to zero before returning.
const NON_ZERO_SENTINEL: u8 = record::ZERO_DEPTH_MASK;

/// Field name propagated through [`record::ZERO_HAS_MODE`] during zero-depth analysis.
const MODE_FIELD: &[u8] = b"mode";

/// Words of the 256-bit hash filter used when checking extension identifier uniqueness.
const EXTENSION_FILTER_WORDS: usize = 4;

/// Bit shift selecting the word of the 256-bit extension hash filter from an 8-bit tag.
const EXTENSION_FILTER_WORD_SHIFT: u8 = 6;

/// Bit mask selecting the bit position within a 64-bit word of the extension hash filter.
const EXTENSION_FILTER_BIT_MASK: u8 = 63;

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// A decoded proof and the scratch its verification needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement<'bytes> {
    /// The decoded proof.
    pub proof: Proof<'bytes>,
    /// Bytes of scratch [`verified_view`] needs.
    pub scratch_size: usize,
}

impl Measurement<'_> {
    /// Placeholder measurement for in-place decoding by [`measure_into`].
    pub const EMPTY: Self = Self { proof: Proof::EMPTY, scratch_size: 0 };
}

/// A verified proof: its digest and its leaves as a registry.
///
/// A proof names the primitives, compacts, unit and bit orders by tag; the view gives them the
/// synthetic type ids from [`Self::synthetic_start`] on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedView<'bytes> {
    /// The chain facts.
    info: DigestFields<'bytes>,
    /// The metadata digest the proof rebuilds.
    digest: [u8; wire::NODE_BYTES],
    /// The extrinsic metadata.
    extrinsic: ExtrinsicMetadata<'bytes>,
    /// The encoded extrinsic metadata.
    extrinsic_encoded: &'bytes [u8],
    /// The call type.
    call_ty: TypeId,
    /// The encoded leaves.
    leaves: &'bytes [u8],
    /// One record per leaf, ordered by type id and variant index.
    records: &'bytes [[u8; record::RECORD_BYTES]],
    /// First synthetic type id.
    synthetic_start: u32,
}

/// The leaves of a verified proof and their records, ordered by type id and variant index.
///
/// A compact [`Resolver`] that borrows only the proof's encoded leaves and verified records,
/// without rebuilding chain facts or extrinsic metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeafView<'bytes> {
    /// The encoded leaves.
    leaves: &'bytes [u8],
    /// One record per leaf.
    records: &'bytes [[u8; record::RECORD_BYTES]],
    /// First synthetic type id.
    synthetic_start: u32,
}

const _: () = assert!(
    size_of::<LeafView<'_>>() == if size_of::<usize>() == 4 { 20 } else { 40 },
    "LeafView stays a compact 20-byte resolver on 32-bit targets",
);

impl<'bytes> LeafView<'bytes> {
    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Rebuilds the leaf view `verified` records over `proof` and `records`, without parsing the
    /// proof's extrinsic metadata or chain facts.
    pub fn reopen(
        proof: &'bytes [u8],
        records: &'bytes [u8],
        verified: &Verified,
    ) -> Result<Self, ProofError> {
        let leaves = verified.leaves.slice_of(proof).map_err(proof::incomplete)?;
        let Some(record_bytes) =
            cast::widen_u32_to_usize(verified.leaf_count).checked_mul(record::RECORD_BYTES)
        else {
            return Err(ProofError::ProofMalformed);
        };
        let records = records.get(..record_bytes).ok_or(ProofError::ProofMalformed)?;
        Ok(Self {
            leaves,
            records: records.as_chunks().0,
            synthetic_start: verified.synthetic_start,
        })
    }

    /// Returns the encoded leaves.
    pub const fn leaves(&self) -> &'bytes [u8] {
        self.leaves
    }

    /// Returns the first synthetic type id.
    pub const fn synthetic_base(&self) -> u32 {
        self.synthetic_start
    }

    /// Returns the type id `reference` names.
    pub fn type_id(&self, reference: TypeRef) -> Result<TypeId, QueryError> {
        if let TypeRef::PerId(id) = reference
            && id >= self.synthetic_start
        {
            return Err(QueryError::UnknownType);
        }
        reference.type_id(self.synthetic_start).map_err(synthetic::query_malformed)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the type `id`: a type of the proof, with the variants of an enum in index order,
    /// or a synthetic type.
    pub fn resolve(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        if id.get() >= self.synthetic_start {
            return synthetic::portable(id, self.synthetic_start);
        }
        let start = self.lower_bound(id.get());
        let record = self.record(start).ok_or(QueryError::UnknownType)?;
        if record.type_id != id.get() {
            return Err(QueryError::UnknownType);
        }
        let entry = wire::entry_at(self.leaves, record.offset_usize())
            .map_err(synthetic::query_malformed)?;
        if entry.type_id != id.get() {
            return Err(QueryError::Malformed);
        }
        self.nominal_portable(start, &entry)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the path of type `id` without decoding its type definition or variant group.
    pub fn path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        if id.get() >= self.synthetic_start {
            return Ok(synthetic::portable(id, self.synthetic_start)?.path);
        }
        let start = self.lower_bound(id.get());
        let record = self.record(start).ok_or(QueryError::UnknownType)?;
        if record.type_id != id.get() {
            return Err(QueryError::UnknownType);
        }
        let input = self
            .leaves
            .get(record.offset_usize()..)
            .filter(|rest| !rest.is_empty())
            .ok_or(QueryError::Malformed)?;
        let (path, _) = Path::decode(input, ()).map_err(synthetic::query_malformed)?;
        Ok(path)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns whether there is a leaf of type `id`.
    pub fn has_type(&self, id: u32) -> bool {
        self.records.get(self.lower_bound(id)).is_some_and(|wire| record_type_id(*wire) == id)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the levels a zero-sized value of `id` nests, or zero when `id` is not zero-sized.
    pub fn zero_depth(&self, id: TypeId) -> Result<u8, QueryError> {
        Ok(zero_depth_flags_in(self.records, self.synthetic_start, id)? & record::ZERO_DEPTH_MASK)
    }

    /// Returns whether a zero-sized value of `id` contains a field named `mode`, directly or
    /// transitively.
    pub(crate) fn zero_has_mode(&self, id: TypeId) -> Result<bool, QueryError> {
        Ok(zero_depth_flags_in(self.records, self.synthetic_start, id)? & record::ZERO_HAS_MODE
            != 0)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the definition of type `id` without re-validating the path's UTF-8 segments.
    pub fn resolve_type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        if id.get() >= self.synthetic_start {
            return synthetic::type_def(id, self.synthetic_start);
        }
        let start = self.lower_bound(id.get());
        let record = self.record(start).ok_or(QueryError::UnknownType)?;
        if record.type_id != id.get() {
            return Err(QueryError::UnknownType);
        }
        if let Some(def) = wire::resolve_leaf_type_def(
            self.leaves,
            record.offset_usize(),
            id.get(),
            self.synthetic_start,
        )? {
            return Ok(def);
        }
        let end = self.upper_bound(start, id.get());
        let group = self.records.get(start..end).ok_or(QueryError::Malformed)?;
        let variants = ProofVariants::try_new(self.leaves, group, self.synthetic_start)
            .map_err(synthetic::query_malformed)?;
        Ok(TypeDef::Variant(Variants::Proof(variants)))
    }

    /// Returns the position of the first record of type `id` or above.
    fn lower_bound(&self, id: u32) -> usize {
        self.records.partition_point(|wire| record_type_id(*wire) < id)
    }

    /// Returns the position after the last record of type `id`, starting at `first`.
    fn upper_bound(&self, first: usize, id: u32) -> usize {
        let Some(rest) = self.records.get(first..) else { return self.records.len() };
        first.saturating_add(rest.partition_point(|wire| record_type_id(*wire) <= id))
    }

    /// Returns the record at `position`, if any.
    fn record(&self, position: usize) -> Option<LeafRecord> {
        self.records.get(position).map(|&wire| LeafRecord::from_wire(wire))
    }

    /// Returns the portable type of the leaf at record index `first`.
    fn nominal_portable(
        &self,
        first: usize,
        entry: &LookupEntry<'bytes>,
    ) -> Result<PortableType<'bytes>, QueryError> {
        let type_def = self.nominal_type_def(first, entry.type_id, &entry.type_def)?;
        Ok(PortableType { type_id: TypeId::new(entry.type_id), path: entry.path, type_def })
    }

    /// Converts a decoded proof leaf definition at record index `first` into a [`TypeDef`].
    fn nominal_type_def(
        &self,
        first: usize,
        type_id: u32,
        definition: &ProofTypeDef<'bytes>,
    ) -> Result<TypeDef<'bytes>, QueryError> {
        let start = self.synthetic_start;
        let form = TypeForm::Proof(start);
        let type_def = match *definition {
            ProofTypeDef::Composite(fields) => {
                TypeDef::Composite(Fields::from_parts(fields.len(), fields.bytes(), form))
            }
            ProofTypeDef::Enumeration(_) => {
                let end = self.upper_bound(first, type_id);
                let group = self.records.get(first..end).ok_or(QueryError::Malformed)?;
                let variants = ProofVariants::try_new(self.leaves, group, start);
                TypeDef::Variant(Variants::Proof(variants.map_err(synthetic::query_malformed)?))
            }
            ProofTypeDef::Sequence(ty) => TypeDef::Sequence(self.type_id(ty)?),
            ProofTypeDef::Array { len, ty } => TypeDef::Array { len, ty: self.type_id(ty)? },
            ProofTypeDef::Tuple(items) => {
                TypeDef::Tuple(TypeIds::from_parts(items.len(), items.bytes(), form))
            }
            ProofTypeDef::BitSequence { num_bytes, order } => {
                TypeDef::BitSequence(synthetic::bit_sequence_def(num_bytes, order, start)?)
            }
        };
        Ok(type_def)
    }
}

impl<'bytes> Resolver<'bytes> for LeafView<'bytes> {
    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        self.resolve(id)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        self.resolve_type_def(id)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        self.leaves
    }

    fn synthetic_start(&self) -> Option<u32> {
        Some(self.synthetic_start)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        let zero = self.zero_depth(id).map_err(sized)?;
        let Some(below) = zero.checked_sub(1) else { return Ok(false) };
        let Ok(()) = depth.require(below) else { return Err(FixedSizeError::NestingTooDeep) };
        Ok(true)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn type_path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        Self::path(self, id)
    }

    // laws: unverified -- returns dynamic Resolver trait object outside SMT subset
    #[inline]
    fn as_dyn(&self) -> Option<&dyn Resolver<'bytes>> {
        Some(self)
    }
}

/// What verification derives besides the records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ViewFacts {
    /// The metadata digest.
    digest: [u8; wire::NODE_BYTES],
    /// The call type.
    call_ty: TypeId,
    /// First synthetic type id.
    synthetic_start: u32,
}

impl ViewFacts {
    /// Returns the view of `proof` with `records`.
    const fn view<'bytes>(
        self,
        proof: &Proof<'bytes>,
        records: &'bytes [[u8; record::RECORD_BYTES]],
    ) -> VerifiedView<'bytes> {
        VerifiedView {
            info: proof.info,
            digest: self.digest,
            extrinsic: proof.extrinsic,
            extrinsic_encoded: proof.extrinsic_encoded,
            call_ty: self.call_ty,
            leaves: proof.leaves.bytes(),
            records,
            synthetic_start: self.synthetic_start,
        }
    }
}

/// Outcome of evaluating one leaf during [`initialize_zero_depths`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZeroOutcome {
    /// Definitively zero-sized with packed depth and `ZERO_HAS_MODE` flag.
    Zero(u8),
    /// Definitively not zero-sized (never needs revisiting in later passes).
    NonZero,
    /// Depends on a child not yet resolved (or belongs to a cycle).
    Pending,
}

/// The children of one leaf whose zero depths and `mode`-field presence are being collected.
struct ZeroScan<'records> {
    /// The records.
    records: &'records [[u8; record::RECORD_BYTES]],
    /// First synthetic type id.
    synthetic_start: u32,
    /// Deepest zero depth among the children seen.
    deepest: u8,
    /// Whether any zero-sized child or field is named `mode`.
    has_mode: bool,
    /// Whether any child is not yet resolved.
    pending: bool,
}

impl ZeroScan<'_> {
    /// Records a child, returning `false` when it is definitively not zero-sized.
    fn child(&mut self, ty: TypeRef) -> Result<bool, ProofError> {
        let id = ty.type_id(self.synthetic_start).map_err(proof::malformed)?;
        if let Some(offset) = id.get().checked_sub(self.synthetic_start) {
            return match offset {
                reference::VOID_OFFSET..=reference::MSB0_OFFSET => {
                    self.deepest = self.deepest.max(1);
                    Ok(true)
                }
                0..reference::VOID_OFFSET => Ok(false),
                _ => Err(ProofError::IncompleteProof),
            };
        }
        let raw = leaf_zero_flags(self.records, id.get()).map_err(proof::incomplete)?;
        let depth = raw & record::ZERO_DEPTH_MASK;
        if depth == 0 {
            self.pending = true;
            return Ok(true);
        }
        if depth == NON_ZERO_SENTINEL || depth == depth::MAX_TYPE_NESTING.saturating_add(1) {
            return Ok(false);
        }
        self.deepest = self.deepest.max(depth);
        if raw & record::ZERO_HAS_MODE != 0 {
            self.has_mode = true;
        }
        Ok(true)
    }
}

impl<'bytes> VerifiedView<'bytes> {
    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Rebuilds the view `verified` records over the `proof` it was verified from and the
    /// `records` its scratch holds from their start, without parsing the proof again.
    pub fn reopen(
        proof: &'bytes [u8],
        records: &'bytes [u8],
        verified: &Verified,
    ) -> Result<Self, ProofError> {
        let view = LeafView::reopen(proof, records, verified)?;
        let extrinsic_encoded = verified.extrinsic.slice_of(proof).map_err(proof::incomplete)?;
        let extensions = verified.signed_extensions(proof)?;
        let start = verified.synthetic_start;
        let extrinsic = ExtrinsicMetadata {
            version: verified.extrinsic_version,
            address_ty: TypeRef::try_from_type_id(verified.address_ty, start)
                .map_err(proof::malformed)?,
            call_ty: TypeRef::try_from_type_id(verified.call_ty, start)
                .map_err(proof::malformed)?,
            signature_ty: TypeRef::try_from_type_id(verified.signature_ty, start)
                .map_err(proof::malformed)?,
            extension_count: verified.extension_count,
            extensions,
        };
        let info = verified.digest_fields(proof)?;
        Ok(Self {
            info,
            digest: verified.digest,
            extrinsic,
            extrinsic_encoded,
            call_ty: verified.call_ty,
            leaves: view.leaves,
            records: view.records,
            synthetic_start: start,
        })
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the chain facts of the view `verified` records in `proof`, without rebuilding the
    /// view or parsing the proof again.
    pub fn info_of(
        proof: &'bytes [u8],
        verified: &Verified,
    ) -> Result<DigestFields<'bytes>, ProofError> {
        verified.digest_fields(proof)
    }

    // laws: unverified -- computes byte offset inside slice via slice::as_ptr
    /// Returns the view as integers over `proof`, the bytes it was verified from.
    pub fn verified(&self, proof: &[u8]) -> Result<Verified, ProofError> {
        let mut verified = Verified::ZERO;
        verified.digest = self.digest;
        verified.call_ty = self.call_ty;
        verified.synthetic_start = self.synthetic_start;
        let source = VerifiedSource {
            leaves: self.leaves,
            extrinsic_encoded: self.extrinsic_encoded,
            extrinsic: self.extrinsic,
            info: self.info,
            leaf_count: self.records.len(),
        };
        populate_verified(proof, &source, &mut verified)?;
        Ok(verified)
    }

    /// Returns the compact leaf resolver of this view.
    pub const fn leaf_view(&self) -> LeafView<'bytes> {
        LeafView {
            leaves: self.leaves,
            records: self.records,
            synthetic_start: self.synthetic_start,
        }
    }

    /// Returns the chain facts.
    pub const fn info(&self) -> &DigestFields<'bytes> {
        &self.info
    }

    /// Returns the metadata digest.
    pub const fn digest(&self) -> &[u8; wire::NODE_BYTES] {
        &self.digest
    }

    /// Returns the extrinsic metadata.
    pub const fn extrinsic(&self) -> &ExtrinsicMetadata<'bytes> {
        &self.extrinsic
    }

    /// Returns the call type.
    pub const fn call_ty(&self) -> TypeId {
        self.call_ty
    }

    /// Returns the type id `reference` names.
    pub fn type_id(&self, reference: TypeRef) -> Result<TypeId, QueryError> {
        self.leaf_view().type_id(reference)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the type `id`: a type of the proof, with the variants of an enum in index order,
    /// or a synthetic type.
    pub fn resolve(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        self.leaf_view().resolve(id)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the path of type `id`.
    pub fn path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        self.leaf_view().path(id)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns whether the proof has a leaf of type `id`.
    pub fn has_type(&self, id: u32) -> bool {
        self.leaf_view().has_type(id)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the levels a zero-sized value of `id` nests, or zero when `id` is not zero-sized.
    pub fn zero_depth(&self, id: TypeId) -> Result<u8, QueryError> {
        self.leaf_view().zero_depth(id)
    }
}

impl<'bytes> Resolver<'bytes> for VerifiedView<'bytes> {
    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        self.leaf_view().portable_type(id)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        self.leaf_view().type_def(id)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        self.leaves
    }

    fn synthetic_start(&self) -> Option<u32> {
        Some(self.synthetic_start)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        self.leaf_view().zero_sized(id, depth)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn type_path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        self.leaf_view().path(id)
    }

    // laws: unverified -- returns dynamic Resolver trait object outside SMT subset
    #[inline]
    fn as_dyn(&self) -> Option<&dyn Resolver<'bytes>> {
        Some(self)
    }
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes a proof directly into `output` and returns the scratch its verification needs, avoiding a
/// by-value `Measurement` return copy on the caller's stack.
// reason: keeps `wire::decode_into` locals out of init frames and avoids a 92-byte sret copy.
#[inline(never)]
pub fn measure_into<'bytes>(
    proof_bytes: &'bytes [u8],
    output: &mut Measurement<'bytes>,
) -> Result<usize, ProofError> {
    let leaf_count = wire::decode_into(proof_bytes, &mut output.proof).map_err(proof::malformed)?;
    let count = cast::widen_u32_to_usize(leaf_count);
    if count == 0 || count != output.proof.leaf_indices.len() {
        *output = Measurement::EMPTY;
        return Err(ProofError::ProofGeometryMismatch);
    }
    let Ok(scratch_size) = scratch_size_for(count) else {
        *output = Measurement::EMPTY;
        return Err(ProofError::ProofMalformed);
    };
    output.scratch_size = scratch_size;
    Ok(scratch_size)
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes a proof and measures the scratch its verification needs.
pub fn measure(proof_bytes: &[u8]) -> Result<Measurement<'_>, ProofError> {
    let mut measurement = Measurement::EMPTY;
    let _: usize = measure_into(proof_bytes, &mut measurement)?;
    Ok(measurement)
}

/// Returns the scratch bytes the records of `leaf_count` leaves need.
pub fn scratch_size_for(leaf_count: usize) -> Result<usize, ProofError> {
    leaf_count.checked_mul(record::RECORD_BYTES).ok_or(ProofError::ProofMalformed)
}

// laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
/// Verifies a measured proof with `scratch` for its records.
pub fn verified_view<'bytes>(
    measurement: &Measurement<'bytes>,
    scratch: &'bytes mut [u8],
) -> Result<VerifiedView<'bytes>, ProofError> {
    let mut verified = Verified::ZERO;
    let records = records_into(measurement, scratch, &mut verified)?;
    let facts = ViewFacts {
        digest: verified.digest,
        call_ty: verified.call_ty,
        synthetic_start: verified.synthetic_start,
    };
    Ok(facts.view(&measurement.proof, records))
}

/// Inputs used to populate [`Verified`] span and scalar fields from a verified proof.
struct VerifiedSource<'bytes> {
    /// The encoded leaves slice inside the proof.
    leaves: &'bytes [u8],
    /// The encoded extrinsic metadata slice inside the proof.
    extrinsic_encoded: &'bytes [u8],
    /// The decoded extrinsic metadata.
    extrinsic: ExtrinsicMetadata<'bytes>,
    /// The chain facts.
    info: DigestFields<'bytes>,
    /// Number of verified leaves.
    leaf_count: usize,
}

/// Populates every field of `output` other than `digest`, `call_ty`, and `synthetic_start`.
fn populate_verified(
    proof_bytes: &[u8],
    source: &VerifiedSource<'_>,
    output: &mut Verified,
) -> Result<(), ProofError> {
    let Ok(leaf_count) = u32::try_from(source.leaf_count) else {
        return Err(ProofError::ProofMalformed);
    };
    let synthetic_start = output.synthetic_start;
    let address_ty =
        source.extrinsic.address_ty.type_id(synthetic_start).map_err(proof::malformed)?;
    let signature_ty =
        source.extrinsic.signature_ty.type_id(synthetic_start).map_err(proof::malformed)?;
    let leaves = ByteSliceRef::locate(proof_bytes, source.leaves).map_err(proof::incomplete)?;
    let extrinsic =
        ByteSliceRef::locate(proof_bytes, source.extrinsic_encoded).map_err(proof::incomplete)?;
    let spec_name = ProofSpan::locate(proof_bytes, source.info.spec_name)?;
    let token_symbol = ProofSpan::locate(proof_bytes, source.info.token_symbol)?;
    let signed_extensions = ProofSpan::locate(proof_bytes, source.extrinsic.extensions)?;
    output.leaves = leaves;
    output.extrinsic = extrinsic;
    output.spec_name = spec_name;
    output.token_symbol = token_symbol;
    output.signed_extensions = signed_extensions;
    output.leaf_count = leaf_count;
    output.extension_count = source.extrinsic.extension_count;
    output.spec_version = source.info.spec_version;
    output.address_ty = address_ty;
    output.signature_ty = signature_ty;
    output.base58_prefix = source.info.base58_prefix;
    output.decimals = source.info.decimals;
    output.extrinsic_version = source.extrinsic.version;
    Ok(())
}

// laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
/// Verifies a measured proof with `scratch` for its records, writes its [`Verified`] record
/// field-by-field into `output` without staging a [`VerifiedView`] or [`Verified`] return value, and
/// returns its compact [`LeafView`].
pub fn into<'bytes>(
    proof_bytes: &[u8],
    measurement: &Measurement<'bytes>,
    scratch: &'bytes mut [u8],
    output: &mut Verified,
) -> Result<LeafView<'bytes>, ProofError> {
    let records = records_into(measurement, scratch, output)?;
    let proof = &measurement.proof;
    let leaves = proof.leaves.bytes();
    let source = VerifiedSource {
        leaves,
        extrinsic_encoded: proof.extrinsic_encoded,
        extrinsic: proof.extrinsic,
        info: proof.info,
        leaf_count: records.len(),
    };
    if let Err(failure) = populate_verified(proof_bytes, &source, output) {
        *output = Verified::ZERO;
        return Err(failure);
    }
    Ok(LeafView { leaves, records, synthetic_start: output.synthetic_start })
}

/// Computes the proof's metadata digest directly into `output` without keeping hash buffers live
/// across type validation.
// reason: separates the 1,800-byte BLAKE3 stack frame from `canonical_order` and `validate_types`.
#[inline(never)]
fn compute_proof_digest(
    proof: &Proof<'_>,
    records: &[[u8; record::RECORD_BYTES]],
    output: &mut [u8; wire::NODE_BYTES],
) -> Result<usize, ProofError> {
    let mut roots = DigestInput {
        type_information_tree_root: root::lookup(proof, records)?,
        extrinsic_metadata_hash: [0_u8; wire::NODE_BYTES],
    };
    hash::blake3_public(proof.extrinsic_encoded, &mut roots.extrinsic_metadata_hash);
    *output = merkle::digest_from_info(&proof.info, &roots)
        .map_err(|_malformed| ProofError::ProofMalformed)?;
    Ok(wire::NODE_BYTES)
}

/// Verifies a measured proof into `scratch`, writing its digest, call type and synthetic start
/// directly into `output`, and returns its leaf records.
// reason: avoids returning a 56-byte `(ViewFacts, &[[u8; 9]])` across the call boundary.
#[inline(never)]
fn records_into<'bytes>(
    measurement: &Measurement<'bytes>,
    scratch: &'bytes mut [u8],
    output: &mut Verified,
) -> Result<&'bytes [[u8; record::RECORD_BYTES]], ProofError> {
    match records_into_inner(measurement, scratch, output) {
        Ok(records) => Ok(records),
        Err(failure) => {
            *output = Verified::ZERO;
            Err(failure)
        }
    }
}

/// Executes proof verification phases into `scratch` and `output`.
fn records_into_inner<'bytes>(
    measurement: &Measurement<'bytes>,
    scratch: &'bytes mut [u8],
    output: &mut Verified,
) -> Result<&'bytes [[u8; record::RECORD_BYTES]], ProofError> {
    let proof = &measurement.proof;
    if scratch.len() < measurement.scratch_size {
        return Err(ProofError::ScratchTooSmall);
    }
    let leaf_count = cast::widen_u32_to_usize(proof.leaves.len());
    if leaf_count == 0 || leaf_count != proof.leaf_indices.len() {
        return Err(ProofError::ProofGeometryMismatch);
    }
    let (records, max_leaf_id) = leaf_records(proof, scratch)?;
    let _: usize = compute_proof_digest(proof, records, &mut output.digest)?;
    canonical_order(proof, records)?;
    let synthetic_start = synthetic::base_from_extrinsic(proof, max_leaf_id)?;
    let call_ty = proof.extrinsic.call_ty.type_id(synthetic_start).map_err(proof::malformed)?;
    let leaves = proof.leaves.bytes();
    output.call_ty = call_ty;
    output.synthetic_start = synthetic_start;
    let _: LeafView<'_> = validate_types(&LeafView { leaves, records, synthetic_start })?;
    let _: SignedExtensions<'_> =
        validate_extension_identifiers(&proof.extrinsic.signed_extensions())?;
    initialize_zero_depths(leaves, synthetic_start, records)?;
    Ok(records)
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Verifies a proof in one step: [`measure`], then [`verified_view`].
pub fn proof_bytes<'bytes>(
    proof_bytes: &'bytes [u8],
    scratch: &'bytes mut [u8],
) -> Result<VerifiedView<'bytes>, ProofError> {
    verified_view(&measure(proof_bytes)?, scratch)
}

/// Writes one record per leaf, in proof order, into `scratch`, returning the records and the
/// maximum type id seen across all leaves and their type references.
// reason: separates leaf-record decoding locals from 2 later phases in `records_into`.
#[inline(never)]
fn leaf_records<'bytes>(
    proof: &Proof<'bytes>,
    scratch: &'bytes mut [u8],
) -> Result<(&'bytes mut [[u8; record::RECORD_BYTES]], Option<u32>), ProofError> {
    let count = cast::widen_u32_to_usize(proof.leaves.len());
    let bytes = count.checked_mul(record::RECORD_BYTES).ok_or(ProofError::ProofMalformed)?;
    let scratch = scratch.get_mut(..bytes).ok_or(ProofError::ScratchTooSmall)?;
    let (records, _) = scratch.as_chunks_mut::<{ record::RECORD_BYTES }>();
    let mut entries = proof.leaves.iter();
    let mut offset: usize = 0;
    let mut maximum = None;
    for slot in records.iter_mut() {
        let entry = entries.next().ok_or(ProofError::ProofMalformed)?.map_err(proof::malformed)?;
        synthetic::include(&mut maximum, entry.type_id);
        synthetic::type_def_maximum(&entry.type_def, &mut maximum)?;
        let Ok(offset_u32) = u32::try_from(offset) else { return Err(ProofError::ProofMalformed) };
        *slot = LeafRecord { type_id: entry.type_id, offset: offset_u32, zero_depth_flags: 0 }
            .to_wire();
        offset = offset.checked_add(entry.encoded.len()).ok_or(ProofError::ProofMalformed)?;
    }
    if entries.next().is_some() || offset != proof.leaves.bytes().len() {
        return Err(ProofError::ProofMalformed);
    }
    Ok((records, maximum))
}

/// Rotates `records` from tree order to RFC-0078 order at the first drop in tree level.
fn rotate_to_canonical(proof: &Proof<'_>, records: &mut [[u8; record::RECORD_BYTES]]) {
    for position in 1..records.len() {
        let level = proof.leaf_index(position).map(merkle::tree_level);
        let previous = proof.leaf_index(position.saturating_sub(1)).map(merkle::tree_level);
        if level < previous
            && let Some((deeper, upper)) = records.split_at_mut_checked(position)
        {
            // reason: three reversals rotate the slice left by `position` without a length check.
            deeper.reverse();
            upper.reverse();
            records.reverse();
            break;
        }
    }
}

/// Puts the records in RFC-0078 order and checks it: ascending by type id, then by variant
/// index, with no variant name repeated within an enum.
///
/// Leaves arrive in tree order, the deepest level first and then the level above; rotating at
/// the first drop in level gives RFC-0078 order.
// reason: separates tree-order rotation locals from 3 sibling phases in `records_into`.
#[inline(never)]
fn canonical_order(
    proof: &Proof<'_>,
    records: &mut [[u8; record::RECORD_BYTES]],
) -> Result<(), ProofError> {
    rotate_to_canonical(proof, records);
    let leaves = proof.leaves.bytes();
    let mut previous: Option<(u32, Option<u8>)> = None;
    for position in 0..records.len() {
        let &wire = records.get(position).ok_or(ProofError::ProofMalformed)?;
        let offset = LeafRecord::from_wire(wire).offset_usize();
        let (type_id, type_def) = wire::type_def_at(leaves, offset).map_err(proof::malformed)?;
        let variant = match type_def {
            ProofTypeDef::Enumeration(enumeration) => {
                let Ok(index) = u8::try_from(enumeration.index) else {
                    return Err(ProofError::ProofMalformed);
                };
                Some((index, enumeration.name))
            }
            ProofTypeDef::Composite(_)
            | ProofTypeDef::Sequence(_)
            | ProofTypeDef::Array { len: _, ty: _ }
            | ProofTypeDef::Tuple(_)
            | ProofTypeDef::BitSequence { num_bytes: _, order: _ } => None,
        };
        if let Some((prior_id, prior_variant)) = previous {
            let _: u32 = check_leaf_order(
                prior_id,
                prior_variant,
                type_id,
                variant.map(|(index, _)| index),
            )?;
        }
        if let Some((index, name)) = variant {
            let tag = cast::truncate_u32_to_u8(name::hash(name));
            if let Some(slot) = records.get_mut(position) {
                record::store_zero_depth(tag, slot);
            }
            let _: &[u8] = check_distinct_name(leaves, records, position, tag, name)?;
            previous = Some((type_id, Some(index)));
        } else {
            previous = Some((type_id, None));
        }
    }
    for slot in records.iter_mut() {
        record::store_zero_depth(0, slot);
    }
    Ok(())
}

/// Checks that `(type_id, variant)` strictly follows `(prior_id, prior_variant)` in canonical
/// proof leaf order, returning `type_id`.
const fn check_leaf_order(
    prior_id: u32,
    prior_variant: Option<u8>,
    type_id: u32,
    variant: Option<u8>,
) -> Result<u32, ProofError> {
    if type_id < prior_id {
        return Err(ProofError::ProofMalformed);
    }
    if type_id != prior_id {
        return Ok(type_id);
    }
    let (Some(before), Some(after)) = (prior_variant, variant) else {
        return Err(ProofError::DuplicateLeaf);
    };
    if after < before {
        return Err(ProofError::ProofMalformed);
    }
    if after == before {
        return Err(ProofError::DuplicateLeaf);
    }
    Ok(type_id)
}

/// Returns `name` once no earlier record of the same type as the one at `position` names the variant
/// `name`; `tag` is the name's hash, which each record holds while the order is checked.
fn check_distinct_name<'name>(
    leaves: &[u8],
    records: &[[u8; record::RECORD_BYTES]],
    position: usize,
    tag: u8,
    name: &'name [u8],
) -> Result<&'name [u8], ProofError> {
    let &wire = records.get(position).ok_or(ProofError::ProofMalformed)?;
    let type_id = record_type_id(wire);
    let earlier_records = records.get(..position).ok_or(ProofError::ProofMalformed)?;
    for &earlier in earlier_records.iter().rev() {
        if record_type_id(earlier) != type_id {
            break;
        }
        let record = LeafRecord::from_wire(earlier);
        if record.zero_depth_flags == tag
            && wire::variant_name_at(leaves, record.offset_usize()).map_err(proof::malformed)?
                == name
        {
            return Err(ProofError::DuplicateLeaf);
        }
    }
    Ok(name)
}

/// Returns the table once each group of records of one type is one leaf, or variants of one enum
/// with one path and distinct indexes, each with a valid definition.
fn validate_types<'bytes>(view: &LeafView<'bytes>) -> Result<LeafView<'bytes>, ProofError> {
    let mut group_start: usize = 0;
    // Bound: each pass advances `group_start` by at least 1 until `view.records.len()`.
    while let Some(&wire) = view.records.get(group_start) {
        let type_id = record_type_id(wire);
        let group_end = view.upper_bound(group_start, type_id).max(group_start.saturating_add(1));
        let group = view.records.get(group_start..group_end).ok_or(ProofError::ProofMalformed)?;
        group_start = validate_group(view, group)?.len().saturating_add(group_start);
    }
    Ok(*view)
}

/// Returns one group of records of one type once it is valid.
// reason: keeps per-group entry locals off the 1 outer loop frame of `validate_types`.
#[inline(never)]
fn validate_group<'group>(
    view: &LeafView<'_>,
    group: &'group [[u8; record::RECORD_BYTES]],
) -> Result<&'group [[u8; record::RECORD_BYTES]], ProofError> {
    let mut wires = group.iter();
    let &first_wire = wires.next().ok_or(ProofError::ProofMalformed)?;
    let first_offset = LeafRecord::from_wire(first_wire).offset_usize();
    let (_, first_def) = wire::type_def_at(view.leaves, first_offset).map_err(proof::malformed)?;
    let mut previous_index = match first_def {
        ProofTypeDef::Enumeration(enumeration) => Some(enumeration.index),
        ProofTypeDef::Composite(_)
        | ProofTypeDef::Sequence(_)
        | ProofTypeDef::Array { len: _, ty: _ }
        | ProofTypeDef::Tuple(_)
        | ProofTypeDef::BitSequence { num_bytes: _, order: _ } => None,
    };
    if group.len() > 1 && previous_index.is_none() {
        return Err(ProofError::DuplicateLeaf);
    }
    let _: ProofTypeDef<'_> = validate_type_def(view, &first_def)?;
    if group.len() <= 1 {
        return Ok(group);
    }
    let first_path = wire::path_bytes_at(view.leaves, first_offset).map_err(proof::malformed)?;
    for &wire in wires {
        let offset = LeafRecord::from_wire(wire).offset_usize();
        let (_, type_def) = wire::type_def_at(view.leaves, offset).map_err(proof::malformed)?;
        let ProofTypeDef::Enumeration(enumeration) = type_def else {
            return Err(ProofError::DuplicateLeaf);
        };
        let path = wire::path_bytes_at(view.leaves, offset).map_err(proof::malformed)?;
        if path != first_path || previous_index == Some(enumeration.index) {
            return Err(ProofError::DuplicateLeaf);
        }
        previous_index = Some(enumeration.index);
        let _: ProofTypeDef<'_> = validate_type_def(view, &type_def)?;
    }
    Ok(group)
}

/// Returns the transaction extensions once no two share an identifier.
fn validate_extension_identifiers<'bytes>(
    extensions: &SignedExtensions<'bytes>,
) -> Result<SignedExtensions<'bytes>, ProofError> {
    let all = extensions.bytes();
    let mut seen = [0_u64; EXTENSION_FILTER_WORDS];
    let mut rest = all;
    for _ in 0..extensions.len() {
        let before = rest.len();
        let (identifier, next_rest) = next_extension_identifier_unchecked(rest)?;
        rest = next_rest;
        let tag = cast::truncate_u32_to_u8(name::hash(identifier));
        let word = usize::from(tag >> EXTENSION_FILTER_WORD_SHIFT);
        let mask = 1_u64.wrapping_shl(u32::from(tag & EXTENSION_FILTER_BIT_MASK));
        let slot = seen.get_mut(word).ok_or(ProofError::ProofMalformed)?;
        if *slot & mask != 0 {
            let _: &[u8] = check_prior_extension_identifiers(all, before, identifier)?;
        } else {
            *slot |= mask;
        }
    }
    Ok(*extensions)
}

/// Rejects `identifier` if it already appeared in the extension prefix before `before` unread
/// bytes, returning `identifier`.
fn check_prior_extension_identifiers<'identifier>(
    all: &[u8],
    before: usize,
    identifier: &'identifier [u8],
) -> Result<&'identifier [u8], ProofError> {
    let mut earlier = all;
    // Bound: consumes one earlier extension per pass while unread bytes exceed `before`.
    while earlier.len() > before {
        let (prior_id, after) = next_extension_identifier_unchecked(earlier)?;
        earlier = after;
        if prior_id == identifier {
            return Err(ProofError::DuplicateExtensionIdentifier);
        }
    }
    Ok(identifier)
}

/// Decodes one extension's raw identifier and skips its two type references without re-validating
/// UTF-8.
fn next_extension_identifier_unchecked(input: &[u8]) -> Result<(&[u8], &[u8]), ProofError> {
    let (identifier, rest) = registry::wire::bytes(input).map_err(proof::malformed)?;
    let (_, rest) = reference::decode(rest).map_err(proof::malformed)?;
    let (_, rest) = reference::decode(rest).map_err(proof::malformed)?;
    Ok((identifier, rest))
}

/// Returns a leaf definition once an enum index fits a byte, a bit store is 1, 2, 4 or 8 bytes,
/// and the types a value of it holds are in the proof.
fn validate_type_def<'bytes>(
    view: &LeafView<'_>,
    definition: &ProofTypeDef<'bytes>,
) -> Result<ProofTypeDef<'bytes>, ProofError> {
    match *definition {
        ProofTypeDef::Composite(fields) => {
            let _: ProofFields<'_> = validate_fields(view, &fields)?;
        }
        ProofTypeDef::Enumeration(enumeration) => {
            let Ok::<u8, _>(_) = u8::try_from(enumeration.index) else {
                return Err(ProofError::ProofMalformed);
            };
            let _: ProofFields<'_> = validate_fields(view, &enumeration.fields)?;
        }
        ProofTypeDef::Sequence(ty) | ProofTypeDef::Array { len: 0, ty } => {
            let _: TypeId = ty.type_id(view.synthetic_start).map_err(proof::malformed)?;
        }
        ProofTypeDef::Array { len: _, ty } => {
            let _: TypeId = validate_type_ref(view, ty)?;
        }
        ProofTypeDef::Tuple(items) => {
            for item in &items {
                let _: TypeId = validate_type_ref(view, item.map_err(proof::malformed)?)?;
            }
        }
        ProofTypeDef::BitSequence { num_bytes, order: _ } => {
            let _: Primitive =
                synthetic::store_primitive(num_bytes).ok_or(ProofError::ProofMalformed)?;
        }
    }
    Ok(*definition)
}

/// Returns the fields once the type of every field is in the proof or synthetic.
fn validate_fields<'bytes>(
    view: &LeafView<'_>,
    fields: &ProofFields<'bytes>,
) -> Result<ProofFields<'bytes>, ProofError> {
    for field in fields {
        let _: TypeId = validate_type_ref(view, field.map_err(proof::malformed)?.ty)?;
    }
    Ok(*fields)
}

/// Returns the type a reference names once it is in the proof or synthetic.
fn validate_type_ref(view: &LeafView<'_>, ty: TypeRef) -> Result<TypeId, ProofError> {
    if let TypeRef::PerId(id) = ty
        && !view.has_type(id)
    {
        return Err(ProofError::IncompleteProof);
    }
    ty.type_id(view.synthetic_start).map_err(proof::malformed)
}

/// Gives every composite, tuple and array whose values encode in zero bytes the levels such a
/// value nests (plus [`record::ZERO_HAS_MODE`] when any contained zero-sized field is named
/// `mode`), one level of the type graph per pass.
fn initialize_zero_depths(
    leaves: &[u8],
    synthetic_start: u32,
    records: &mut [[u8; record::RECORD_BYTES]],
) -> Result<(), ProofError> {
    for _ in 0..=depth::MAX_TYPE_NESTING {
        let mut changed = false;
        for position in 0..records.len() {
            let &wire = records.get(position).ok_or(ProofError::ProofMalformed)?;
            if record::zero_depth_flags(wire) != 0 {
                continue;
            }
            let offset = LeafRecord::from_wire(wire).offset_usize();
            match zero_depth_of_leaf(leaves, records, synthetic_start, offset)? {
                ZeroOutcome::Zero(flags) => {
                    let slot = records.get_mut(position).ok_or(ProofError::ProofMalformed)?;
                    record::store_zero_depth(flags, slot);
                    changed = true;
                }
                ZeroOutcome::NonZero => {
                    let slot = records.get_mut(position).ok_or(ProofError::ProofMalformed)?;
                    record::store_zero_depth(NON_ZERO_SENTINEL, slot);
                }
                ZeroOutcome::Pending => {}
            }
        }
        if !changed {
            break;
        }
    }
    for slot in records.iter_mut() {
        if record::zero_depth_flags(*slot) == NON_ZERO_SENTINEL {
            record::store_zero_depth(0, slot);
        }
    }
    Ok(())
}

/// Evaluates whether the leaf at `offset` is zero-sized, definitively non-zero, or pending.
fn zero_depth_of_leaf(
    leaves: &[u8],
    records: &[[u8; record::RECORD_BYTES]],
    synthetic_start: u32,
    offset: usize,
) -> Result<ZeroOutcome, ProofError> {
    let mut scan =
        ZeroScan { records, synthetic_start, deepest: 0, has_mode: false, pending: false };
    match wire::zero_leaf_at(leaves, offset).map_err(proof::malformed)? {
        ZeroLeaf::NonZero => return Ok(ZeroOutcome::NonZero),
        ZeroLeaf::Array { len: 0, ty: _ } => return Ok(ZeroOutcome::Zero(1)),
        ZeroLeaf::Array { len: _, ty } => {
            if !scan.child(ty)? {
                return Ok(ZeroOutcome::NonZero);
            }
        }
        ZeroLeaf::Tuple { count, items } => {
            let mut rest = items;
            for _ in 0..count {
                let (ty, after) = reference::decode(rest).map_err(proof::malformed)?;
                rest = after;
                if !scan.child(ty)? {
                    return Ok(ZeroOutcome::NonZero);
                }
            }
        }
        ZeroLeaf::Composite { count, fields } => {
            let mut rest = fields;
            for _ in 0..count {
                let (field, after) =
                    wire::next_field_name_type_unchecked(rest).map_err(proof::malformed)?;
                rest = after;
                if field.name == Some(MODE_FIELD) {
                    scan.has_mode = true;
                }
                if !scan.child(field.ty)? {
                    return Ok(ZeroOutcome::NonZero);
                }
            }
        }
    }
    if scan.pending {
        return Ok(ZeroOutcome::Pending);
    }
    let depth = scan.deepest.checked_add(1).ok_or(ProofError::ProofMalformed)?;
    if depth > depth::MAX_TYPE_NESTING.saturating_add(1) {
        return Ok(ZeroOutcome::NonZero);
    }
    let flags = if scan.has_mode { depth | record::ZERO_HAS_MODE } else { depth };
    Ok(ZeroOutcome::Zero(flags))
}

/// Returns the packed zero-depth flags byte of `id` among `records` and the synthetic types from
/// `synthetic_start`.
fn zero_depth_flags_in(
    records: &[[u8; record::RECORD_BYTES]],
    synthetic_start: u32,
    id: TypeId,
) -> Result<u8, QueryError> {
    if let Some(offset) = id.get().checked_sub(synthetic_start) {
        return match offset {
            reference::VOID_OFFSET..=reference::MSB0_OFFSET => Ok(1),
            0..reference::VOID_OFFSET => Ok(0),
            _ => Err(QueryError::UnknownType),
        };
    }
    leaf_zero_flags(records, id.get())
}

/// Returns the raw zero-depth flags byte of leaf type `id` in `records`.
fn leaf_zero_flags(records: &[[u8; record::RECORD_BYTES]], id: u32) -> Result<u8, QueryError> {
    let position = records.partition_point(|wire| record_type_id(*wire) < id);
    let &wire = records.get(position).ok_or(QueryError::UnknownType)?;
    let record = LeafRecord::from_wire(wire);
    if record.type_id != id {
        return Err(QueryError::UnknownType);
    }
    Ok(record.zero_depth_flags)
}

/// Returns the type id of a record.
const fn record_type_id(wire: [u8; record::RECORD_BYTES]) -> u32 {
    let [b0, b1, b2, b3, ..] = wire;
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// Returns the failure of a zero-size lookup whose type lookup failed.
const fn sized(failure: QueryError) -> FixedSizeError {
    match failure {
        QueryError::Malformed => FixedSizeError::Malformed,
        QueryError::UnknownType => FixedSizeError::UnknownType,
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use vectors::metadata_proof;

    use super::*;
    use crate::proof::wire::Leaves;
    use crate::registry::bits::BitOrder;
    use crate::registry::wire::ViewError;
    use crate::value::walk;

    /// Seven leaves: a cycle through two composites, a dynamic sequence, a zero array, two
    /// arrays of the cycle and a unit composite.
    const ZERO_FACTS: [u8; 42] = [
        0, 4, 4, 22, 0, 0, 0, 3, 0, 0, 0, 0, 22, 0, 4, 0, 3, 1, 0, 0, 0, 22, 4, 8, 0, 2, 22, 0, 12,
        0, 4, 4, 0, 16, 0, 4, 0, 20, 0, 0, 0, 24,
    ];

    /// Returns the bytes of the external proof.
    fn external_proof() -> Vec<u8> {
        let cell = metadata_proof::EXTERNAL.rows().next().unwrap().get("proof").unwrap();
        let mut output = alloc::vec![0_u8; cell.byte_len()];
        cell.parse_bytes_into(&mut output).unwrap();
        output
    }

    #[test]
    fn proof_zero_facts_distinguish_cycles_dynamic_leaves_and_zero_arrays() {
        let leaves = Leaves::from_parts(7, &ZERO_FACTS, ());
        let mut records = [[0_u8; record::RECORD_BYTES]; 7];
        let mut offset = 0_usize;
        // reason: the seven records hold the seven leaves.
        for (slot, entry) in records.iter_mut().zip(&leaves) {
            let entry = entry.unwrap();
            *slot = LeafRecord {
                type_id: entry.type_id,
                offset: u32::try_from(offset).unwrap(),
                zero_depth_flags: 0,
            }
            .to_wire();
            offset += entry.encoded.len();
        }
        let table = LeafView { leaves: &ZERO_FACTS, records: &records, synthetic_start: 7 };
        for entry in &leaves {
            let definition = entry.unwrap().type_def;
            assert_eq!(validate_type_def(&table, &definition), Ok(definition));
        }
        assert_eq!(initialize_zero_depths(&ZERO_FACTS, 7, &mut records), Ok(()));
        let depths: Vec<u8> = records
            .iter()
            .map(|wire| record::zero_depth_flags(*wire) & record::ZERO_DEPTH_MASK)
            .collect();
        assert_eq!(depths, [0, 1, 2, 0, 0, 1, 1]);
        let info = DigestFields {
            spec_version: 0,
            spec_name: b"",
            base58_prefix: 0,
            decimals: 0,
            token_symbol: b"",
        };
        let extrinsic = ExtrinsicMetadata {
            version: 4,
            address_ty: TypeRef::Void,
            call_ty: TypeRef::Void,
            signature_ty: TypeRef::Void,
            extension_count: 0,
            extensions: &[],
        };
        let facts = ViewFacts { digest: [0; 32], call_ty: TypeId::new(0), synthetic_start: 7 };
        let placeholder = placeholder_proof();
        let proof = Proof {
            leaves,
            leaf_indices: placeholder.leaf_indices,
            nodes: placeholder.nodes,
            extrinsic,
            extrinsic_encoded: placeholder.extrinsic_encoded,
            info,
        };
        let view = facts.view(&proof, &records);
        let terminal = Depth::try_from_level(depth::MAX_TYPE_NESTING).unwrap();
        assert_eq!(view.zero_sized(TypeId::new(1), terminal), Ok(true));
        assert_eq!(view.zero_sized(TypeId::new(2), terminal), Err(FixedSizeError::NestingTooDeep));
        assert!(walk::validate(&view, TypeId::new(0), &[]).is_err());
        assert_eq!(walk::validate(&view, TypeId::new(3), &[0]), Ok(()));
    }

    /// Returns a proof of no leaves, whose fields a test replaces.
    /// Returns `base` with these address and signature types and these extensions.
    fn extrinsic_with<'bytes>(
        base: &ExtrinsicMetadata<'bytes>,
        types: [TypeRef; 2],
        extension_count: u32,
        extensions: &'bytes [u8],
    ) -> ExtrinsicMetadata<'bytes> {
        let [address_ty, signature_ty] = types;
        ExtrinsicMetadata {
            version: base.version,
            address_ty,
            call_ty: base.call_ty,
            signature_ty,
            extension_count,
            extensions,
        }
    }

    /// Returns `proof` with `extrinsic`.
    fn with_extrinsic<'bytes>(
        proof: &Proof<'bytes>,
        extrinsic: &ExtrinsicMetadata<'bytes>,
    ) -> Proof<'bytes> {
        Proof {
            leaves: proof.leaves,
            leaf_indices: proof.leaf_indices,
            nodes: proof.nodes,
            extrinsic: *extrinsic,
            extrinsic_encoded: proof.extrinsic_encoded,
            info: proof.info,
        }
    }

    fn placeholder_proof<'bytes>() -> Proof<'bytes> {
        let decoded = wire::decode(&[0, 0, 0, 4, 21, 21, 21, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        decoded.unwrap()
    }

    #[test]
    fn proof_bit_sequence_formats_and_char_synthetic_types_validate() {
        let table = LeafView { leaves: &[], records: &[], synthetic_start: 100 };
        for num_bytes in [1_u8, 2, 4, 8] {
            let definition = ProofTypeDef::BitSequence { num_bytes, order: BitOrder::Lsb0 };
            assert_eq!(validate_type_def(&table, &definition), Ok(definition));
        }
        for num_bytes in [0_u8, 3, 16] {
            let definition = ProofTypeDef::BitSequence { num_bytes, order: BitOrder::Msb0 };
            assert_eq!(validate_type_def(&table, &definition), Err(ProofError::ProofMalformed));
        }
        let character = synthetic::portable(TypeId::new(101), 100).unwrap();
        assert_eq!(character.type_def, TypeDef::Primitive(Primitive::Char));
        let lsb0 = synthetic::portable(TypeId::new(122), 100).unwrap();
        let segments: Vec<&[u8]> = lsb0.path.iter().map(Result::unwrap).collect();
        assert_eq!(segments, [&b"bitvec"[..], b"order", b"Lsb0"]);
    }

    #[test]
    fn proof_wire_counts_and_tree_geometry_fail_closed() {
        let mut exact_34 = [0_u8; 34];
        exact_34[0] = 0x88;
        assert_eq!(wire::decode(&exact_34).unwrap_err(), ViewError::Malformed);
        assert_eq!(
            wire::decode(&[0x03, 0xFF, 0xFF, 0xFF, 0xFF]).unwrap_err(),
            ViewError::Malformed
        );
        assert_eq!(merkle::tree_level(0), 0);
        assert_eq!(merkle::tree_level(u32::MAX), 32);
        assert_eq!(merkle::ancestor_index(u32::MAX, 32), Some(0));
        assert_eq!(merkle::tree_children(u32::MAX / 2), None);
    }

    #[test]
    fn verified_proofs_reject_overflowing_references_and_duplicate_extension_identifiers() {
        let bytes = external_proof();
        let original = wire::decode(&bytes).unwrap();
        let overflowing = TypeRef::PerId(u32::MAX);
        let base = original.extrinsic;
        for extrinsic in [
            extrinsic_with(
                &base,
                [overflowing, base.signature_ty],
                base.extension_count,
                base.extensions,
            ),
            extrinsic_with(
                &base,
                [base.address_ty, overflowing],
                base.extension_count,
                base.extensions,
            ),
        ] {
            let proof = with_extrinsic(&original, &extrinsic);
            assert_eq!(
                synthetic::base_from_extrinsic(&proof, None),
                Err(ProofError::ProofMalformed)
            );
        }
        let explicit_overflow =
            [20, b'C', b'h', b'e', b'c', b'k', 22, 3, 0xFF, 0xFF, 0xFF, 0xFF, 3];
        let implicit_overflow =
            [20, b'C', b'h', b'e', b'c', b'k', 3, 22, 3, 0xFF, 0xFF, 0xFF, 0xFF];
        for extensions in [&explicit_overflow[..], &implicit_overflow[..]] {
            let decoded = SignedExtensions::from_parts(1, extensions, ()).iter().next();
            assert!(decoded.is_some_and(|extension| extension.is_ok()));
            let types = [base.address_ty, base.signature_ty];
            let extrinsic = extrinsic_with(&base, types, 1, extensions);
            let proof = with_extrinsic(&original, &extrinsic);
            assert_eq!(
                synthetic::base_from_extrinsic(&proof, None),
                Err(ProofError::ProofMalformed)
            );
        }
        let twice =
            [20, b'C', b'h', b'e', b'c', b'k', 3, 4, 20, b'C', b'h', b'e', b'c', b'k', 3, 4];
        let duplicated = SignedExtensions::from_parts(2, &twice, ());
        let refused = validate_extension_identifiers(&duplicated);
        assert_eq!(refused, Err(ProofError::DuplicateExtensionIdentifier));
    }

    #[test]
    fn verified_caches_proof_facts_and_reopens_leaf_view_without_reparsing() {
        let bytes = external_proof();
        let expected = measure(&bytes).unwrap();
        let expected_info = expected.proof.info;
        let expected_extrinsic = expected.proof.extrinsic;
        let mut scratch = alloc::vec![0_u8; expected.scratch_size];
        let (verified, expected_call_ty, expected_digest) = {
            let view = proof_bytes(&bytes, &mut scratch).unwrap();
            let verified = view.verified(&bytes).unwrap();
            (verified, view.call_ty(), *view.digest())
        };
        assert_eq!(verified.spec_name(&bytes), Ok(expected_info.spec_name));
        assert_eq!(verified.spec_version(), expected_info.spec_version);
        assert_eq!(verified.base58_prefix(), expected_info.base58_prefix);
        assert_eq!(verified.decimals(), expected_info.decimals);
        assert_eq!(verified.token_symbol(&bytes), Ok(expected_info.token_symbol));
        assert_eq!(verified.extrinsic_version(), expected_extrinsic.version);
        assert_eq!(verified.extension_count(), expected_extrinsic.extension_count);
        assert_eq!(verified.call_ty(), expected_call_ty);
        assert_eq!(verified.digest(), &expected_digest);
        assert_eq!(verified.digest_fields(&bytes), Ok(expected_info));
        assert_eq!(verified.signed_extensions(&bytes), Ok(expected_extrinsic.extensions));
        let reopened = VerifiedView::reopen(&bytes, &scratch, &verified).unwrap();
        assert_eq!(reopened.info(), &expected_info);
        assert_eq!(reopened.extrinsic(), &expected_extrinsic);
        let leaf = LeafView::reopen(&bytes, &scratch, &verified).unwrap();
        assert_eq!(leaf, reopened.leaf_view());
        assert_eq!(leaf.resolve(verified.call_ty()), reopened.resolve(verified.call_ty()));
        assert_eq!(leaf.path(verified.call_ty()), reopened.path(verified.call_ty()));
        let mut forged = verified;
        forged.spec_name = ProofSpan { offset: u32::MAX, len: 1 };
        assert_eq!(forged.spec_name(&bytes), Err(ProofError::ProofMalformed));
        assert_eq!(VerifiedView::info_of(&bytes, &forged), Err(ProofError::ProofMalformed));
    }

    #[test]
    fn leaf_view_and_proof_value_reject_forged_synthetic_root_per_id() {
        let bytes = external_proof();
        let measurement = measure(&bytes).unwrap();
        let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
        let view = verified_view(&measurement, &mut scratch).unwrap();
        let synthetic_start = view.leaf_view().synthetic_base();
        assert_eq!(view.type_id(TypeRef::PerId(synthetic_start)), Err(QueryError::UnknownType));
        assert_eq!(
            view.type_id(TypeRef::PerId(synthetic_start.saturating_add(3))),
            Err(QueryError::UnknownType)
        );
        let mut envelope = Vec::from([1_u8, 22]);
        let mut compact_buf = [0_u8; bittensor_scale::compact::MAX_ENCODED_BYTES];
        let written =
            bittensor_scale::compact::encode_into(u128::from(synthetic_start), &mut compact_buf)
                .unwrap();
        envelope.extend_from_slice(&compact_buf[..written]);
        envelope.extend_from_slice(&bytes);
        let mut scratch2 = alloc::vec![0_u8; measurement.scratch_size];
        assert_eq!(
            proof::value::ProofValueCursor::open(&envelope, &[0], &mut scratch2),
            Err(ProofError::IncompleteProof)
        );
        let mut verified = Verified::ZERO;
        assert_eq!(
            proof::value::verify_measured_into(
                &bytes,
                synthetic_start,
                &measurement,
                &[0],
                &mut scratch2,
                &mut verified,
            ),
            Err(ProofError::IncompleteProof)
        );
        assert_eq!(verified, Verified::ZERO);
    }
}
