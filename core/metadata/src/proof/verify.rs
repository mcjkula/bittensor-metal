//! Verification of an RFC-0078 proof: the leaves and sibling hashes rebuild the tree root, the
//! digest follows from it, and the leaves become a registry that values are read against.

use crypto::hash;

use crate::cast;
use crate::decode::encoding::ByteSliceRef;
use crate::decode::{FixedSizeError, QueryError};
use crate::depth::{self, Depth};
use crate::proof::merkle::{self, DigestInput};
use crate::proof::record::{self, LeafRecord, ProofVariants};
use crate::proof::verified::{ProofSpan, Verified};
use crate::proof::wire::{
    self, DigestFields, ExtrinsicMetadata, LookupEntry, Proof, ProofFields, ProofTypeDef,
    SignedExtensions,
};
use crate::proof::{self, ProofError, root, synthetic};
use crate::registry::field::Fields;
use crate::registry::path::Path;
use crate::registry::reference::{self, TypeRef};
use crate::registry::variant::Variants;
use crate::registry::{PortableType, Primitive, TypeDef, TypeForm, TypeId, TypeIds, name};
use crate::value::Resolver;

/// Bytes the records may need to reach a four-byte boundary; the C API's scratch sizes count
/// them.
const ALIGNMENT_SLACK: usize = 3;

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
        reference.type_id(self.synthetic_start).map_err(synthetic::query_malformed)
    }

    /// Returns the type `id`: a type of the proof, with the variants of an enum in index order,
    /// or a synthetic type.
    pub fn resolve(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        if id.get() >= self.synthetic_start {
            return synthetic::portable(id, self.synthetic_start);
        }
        let start = self.lower_bound(id.get());
        let record = self.record(start).ok_or(QueryError::UnknownType)??;
        let entry =
            wire::entry_at(self.leaves, record.offset).map_err(synthetic::query_malformed)?;
        if entry.type_id != id.get() {
            return Err(QueryError::UnknownType);
        }
        self.nominal_portable(start, &entry)
    }

    /// Returns the path of type `id` without decoding its type definition or variant group.
    pub fn path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        if id.get() >= self.synthetic_start {
            return Ok(synthetic::portable(id, self.synthetic_start)?.path);
        }
        let start = self.lower_bound(id.get());
        let record = self.record(start).ok_or(QueryError::UnknownType)??;
        if record.type_id != id.get() {
            return Err(QueryError::UnknownType);
        }
        let input = self
            .leaves
            .get(record.offset..)
            .filter(|rest| !rest.is_empty())
            .ok_or(QueryError::Malformed)?;
        let (path, _) = Path::decode(input, ()).map_err(synthetic::query_malformed)?;
        Ok(path)
    }

    /// Returns whether there is a leaf of type `id`.
    pub fn has_type(&self, id: u32) -> bool {
        self.records.get(self.lower_bound(id)).is_some_and(|wire| record_type_id(*wire) == id)
    }

    /// Returns the levels a zero-sized value of `id` nests, or zero when `id` is not zero-sized.
    pub fn zero_depth(&self, id: TypeId) -> Result<u8, QueryError> {
        zero_depth_in(self.records, self.synthetic_start, id)
    }

    /// Returns the definition of type `id` without re-validating the path's UTF-8 segments.
    pub fn resolve_type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        if id.get() >= self.synthetic_start {
            return Ok(synthetic::portable(id, self.synthetic_start)?.type_def);
        }
        let start = self.lower_bound(id.get());
        let record = self.record(start).ok_or(QueryError::UnknownType)??;
        let (entry_id, def) =
            wire::type_def_at(self.leaves, record.offset).map_err(synthetic::query_malformed)?;
        if entry_id != id.get() {
            return Err(QueryError::UnknownType);
        }
        self.nominal_type_def(start, entry_id, &def)
    }

    /// Returns the position of the first record of type `id` or above.
    fn lower_bound(&self, id: u32) -> usize {
        self.records.partition_point(|wire| record_type_id(*wire) < id)
    }

    /// Returns the position after the last record of type `id`.
    fn upper_bound(&self, id: u32) -> usize {
        self.records.partition_point(|wire| record_type_id(*wire) <= id)
    }

    /// Returns the record at `position`, if any.
    fn record(&self, position: usize) -> Option<Result<LeafRecord, QueryError>> {
        let wire = self.records.get(position)?;
        Some(LeafRecord::decode(*wire).map_err(synthetic::query_malformed))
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
                let end = self.upper_bound(type_id);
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
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        self.resolve(id)
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        self.resolve_type_def(id)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        self.leaves
    }

    fn synthetic_start(&self) -> Option<u32> {
        Some(self.synthetic_start)
    }

    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        let zero = self.zero_depth(id).map_err(sized)?;
        let Some(below) = zero.checked_sub(1) else { return Ok(false) };
        let Ok(()) = depth.require(below) else { return Err(FixedSizeError::NestingTooDeep) };
        Ok(true)
    }

    fn type_path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        Self::path(self, id)
    }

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

/// The children of one leaf whose zero depths are being collected.
struct ZeroScan<'records> {
    /// The records.
    records: &'records [[u8; record::RECORD_BYTES]],
    /// First synthetic type id.
    synthetic_start: u32,
    /// Deepest zero depth among the children seen.
    deepest: u8,
}

impl ZeroScan<'_> {
    /// Records a child and returns whether it is known to be zero-sized.
    fn child(&mut self, ty: TypeRef) -> Result<bool, ProofError> {
        let id = ty.type_id(self.synthetic_start).map_err(proof::malformed)?;
        let depth = zero_depth_in(self.records, self.synthetic_start, id);
        let depth = depth.map_err(proof::incomplete)?;
        self.deepest = self.deepest.max(depth);
        Ok(depth != 0 && depth != depth::MAX_TYPE_NESTING.saturating_add(1))
    }
}

impl<'bytes> VerifiedView<'bytes> {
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

    /// Returns the chain facts of the view `verified` records in `proof`, without rebuilding the
    /// view or parsing the proof again.
    pub fn info_of(
        proof: &'bytes [u8],
        verified: &Verified,
    ) -> Result<DigestFields<'bytes>, ProofError> {
        verified.digest_fields(proof)
    }

    /// Returns the view as integers over `proof`, the bytes it was verified from.
    pub fn verified(&self, proof: &[u8]) -> Result<Verified, ProofError> {
        let Ok(leaf_count) = u32::try_from(self.records.len()) else {
            return Err(ProofError::ProofMalformed);
        };
        let address_ty =
            self.extrinsic.address_ty.type_id(self.synthetic_start).map_err(proof::malformed)?;
        let signature_ty =
            self.extrinsic.signature_ty.type_id(self.synthetic_start).map_err(proof::malformed)?;
        Ok(Verified {
            leaves: ByteSliceRef::locate(proof, self.leaves).map_err(proof::incomplete)?,
            extrinsic: ByteSliceRef::locate(proof, self.extrinsic_encoded)
                .map_err(proof::incomplete)?,
            spec_name: ProofSpan::locate(proof, self.info.spec_name)?,
            token_symbol: ProofSpan::locate(proof, self.info.token_symbol)?,
            signed_extensions: ProofSpan::locate(proof, self.extrinsic.extensions)?,
            leaf_count,
            extension_count: self.extrinsic.extension_count,
            spec_version: self.info.spec_version,
            address_ty,
            call_ty: self.call_ty,
            signature_ty,
            synthetic_start: self.synthetic_start,
            base58_prefix: self.info.base58_prefix,
            decimals: self.info.decimals,
            extrinsic_version: self.extrinsic.version,
            digest: self.digest,
        })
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

    /// Returns the type `id`: a type of the proof, with the variants of an enum in index order,
    /// or a synthetic type.
    pub fn resolve(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        self.leaf_view().resolve(id)
    }

    /// Returns the path of type `id`.
    pub fn path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        self.leaf_view().path(id)
    }

    /// Returns whether the proof has a leaf of type `id`.
    pub fn has_type(&self, id: u32) -> bool {
        self.leaf_view().has_type(id)
    }

    /// Returns the levels a zero-sized value of `id` nests, or zero when `id` is not zero-sized.
    pub fn zero_depth(&self, id: TypeId) -> Result<u8, QueryError> {
        self.leaf_view().zero_depth(id)
    }
}

impl<'bytes> Resolver<'bytes> for VerifiedView<'bytes> {
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        self.leaf_view().portable_type(id)
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        self.leaf_view().type_def(id)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        self.leaves
    }

    fn synthetic_start(&self) -> Option<u32> {
        Some(self.synthetic_start)
    }

    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        self.leaf_view().zero_sized(id, depth)
    }

    fn type_path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        self.leaf_view().path(id)
    }

    #[inline]
    fn as_dyn(&self) -> Option<&dyn Resolver<'bytes>> {
        Some(self)
    }
}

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
        return Err(ProofError::ProofGeometryMismatch);
    }
    let scratch_size = scratch_size_for(count)?;
    output.scratch_size = scratch_size;
    Ok(scratch_size)
}

/// Decodes a proof and measures the scratch its verification needs.
pub fn measure(proof_bytes: &[u8]) -> Result<Measurement<'_>, ProofError> {
    let mut measurement = Measurement::EMPTY;
    let _: usize = measure_into(proof_bytes, &mut measurement)?;
    Ok(measurement)
}

/// Returns the scratch bytes the records of `leaf_count` leaves need.
pub fn scratch_size_for(leaf_count: usize) -> Result<usize, ProofError> {
    let records = leaf_count.checked_mul(record::RECORD_BYTES).ok_or(ProofError::ProofMalformed)?;
    records.checked_add(ALIGNMENT_SLACK).ok_or(ProofError::ProofMalformed)
}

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
    let Ok(leaf_count) = u32::try_from(records.len()) else {
        return Err(ProofError::ProofMalformed);
    };
    let synthetic_start = output.synthetic_start;
    let address_ty =
        proof.extrinsic.address_ty.type_id(synthetic_start).map_err(proof::malformed)?;
    let signature_ty =
        proof.extrinsic.signature_ty.type_id(synthetic_start).map_err(proof::malformed)?;
    let leaves = proof.leaves.bytes();
    output.leaves = ByteSliceRef::locate(proof_bytes, leaves).map_err(proof::incomplete)?;
    output.extrinsic =
        ByteSliceRef::locate(proof_bytes, proof.extrinsic_encoded).map_err(proof::incomplete)?;
    output.spec_name = ProofSpan::locate(proof_bytes, proof.info.spec_name)?;
    output.token_symbol = ProofSpan::locate(proof_bytes, proof.info.token_symbol)?;
    output.signed_extensions = ProofSpan::locate(proof_bytes, proof.extrinsic.extensions)?;
    output.leaf_count = leaf_count;
    output.extension_count = proof.extrinsic.extension_count;
    output.spec_version = proof.info.spec_version;
    output.address_ty = address_ty;
    output.signature_ty = signature_ty;
    output.base58_prefix = proof.info.base58_prefix;
    output.decimals = proof.info.decimals;
    output.extrinsic_version = proof.extrinsic.version;
    Ok(LeafView { leaves, records, synthetic_start })
}

/// Computes the proof's metadata digest directly into `output` without keeping hash buffers live
/// across type validation.
// reason: separates the 1,800-byte BLAKE3 stack frame from `canonical_order` and `validate_types`.
#[inline(never)]
fn compute_proof_digest(
    proof: &Proof<'_>,
    output: &mut [u8; wire::NODE_BYTES],
) -> Result<usize, ProofError> {
    let mut roots = DigestInput {
        type_information_tree_root: root::lookup(proof)?,
        extrinsic_metadata_hash: [0_u8; wire::NODE_BYTES],
    };
    hash::blake3_public(proof.extrinsic_encoded, &mut roots.extrinsic_metadata_hash);
    *output = merkle::digest_from_info(&proof.info, &roots)
        .map_err(|_malformed| ProofError::ProofMalformed)?;
    Ok(wire::NODE_BYTES)
}

/// Verifies a measured proof into `scratch`, writing its digest, call type and synthetic start
/// directly into `output`, and returns its leaf records.
// reason: avoids returning a 56-byte `(ViewFacts, &[[u8; 12]])` across the call boundary.
#[inline(never)]
fn records_into<'bytes>(
    measurement: &Measurement<'bytes>,
    scratch: &'bytes mut [u8],
    output: &mut Verified,
) -> Result<&'bytes [[u8; record::RECORD_BYTES]], ProofError> {
    let proof = &measurement.proof;
    if scratch.len() < measurement.scratch_size {
        return Err(ProofError::ScratchTooSmall);
    }
    let _: usize = compute_proof_digest(proof, &mut output.digest)?;
    let records = leaf_records(proof, scratch)?;
    canonical_order(proof, records)?;
    let synthetic_start = synthetic::base(proof)?;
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

/// Verifies a proof in one step: [`measure`], then [`verified_view`].
pub fn proof_bytes<'bytes>(
    proof_bytes: &'bytes [u8],
    scratch: &'bytes mut [u8],
) -> Result<VerifiedView<'bytes>, ProofError> {
    verified_view(&measure(proof_bytes)?, scratch)
}

/// Writes one record per leaf, in proof order, into `scratch`.
// reason: separates leaf-record decoding locals from 2 later phases in `records_into`.
#[inline(never)]
fn leaf_records<'bytes>(
    proof: &Proof<'bytes>,
    scratch: &'bytes mut [u8],
) -> Result<&'bytes mut [[u8; record::RECORD_BYTES]], ProofError> {
    let count = cast::widen_u32_to_usize(proof.leaves.len());
    let bytes = count.checked_mul(record::RECORD_BYTES).ok_or(ProofError::ProofMalformed)?;
    let scratch = scratch.get_mut(..bytes).ok_or(ProofError::ScratchTooSmall)?;
    let (records, _) = scratch.as_chunks_mut::<{ record::RECORD_BYTES }>();
    let mut entries = proof.leaves.iter();
    let mut offset: usize = 0;
    for slot in records.iter_mut() {
        let entry = entries.next().ok_or(ProofError::ProofMalformed)?.map_err(proof::malformed)?;
        *slot = LeafRecord { type_id: entry.type_id, offset, zero_depth: 0 }.to_wire();
        offset = offset.checked_add(entry.encoded.len()).ok_or(ProofError::ProofMalformed)?;
    }
    if entries.next().is_some() || offset != proof.leaves.bytes().len() {
        return Err(ProofError::ProofMalformed);
    }
    Ok(records)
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
    let leaves = proof.leaves.bytes();
    let mut previous: Option<LookupEntry<'_>> = None;
    for position in 0..records.len() {
        let wire = records.get(position).ok_or(ProofError::ProofMalformed)?;
        let entry = entry_of(leaves, *wire)?;
        let name = variant_name(&entry);
        let tag = cast::truncate_u32_to_u8(name::hash(name));
        if let Some(slot) = records.get_mut(position) {
            record::store_zero_depth(tag, slot);
        }
        let _: &[u8] = check_distinct_name(leaves, records, position, tag, name)?;
        previous = Some(match previous {
            Some(prior) => in_order(&prior, entry)?,
            None => entry,
        });
    }
    for slot in records.iter_mut() {
        record::store_zero_depth(0, slot);
    }
    Ok(())
}

/// Returns `entry` once it does not precede `prior` in RFC-0078 order.
const fn in_order<'bytes>(
    prior: &LookupEntry<'_>,
    entry: LookupEntry<'bytes>,
) -> Result<LookupEntry<'bytes>, ProofError> {
    if entry.type_id < prior.type_id {
        return Err(ProofError::ProofMalformed);
    }
    if let (ProofTypeDef::Enumeration(before), ProofTypeDef::Enumeration(after)) =
        (prior.type_def, entry.type_def)
        && entry.type_id == prior.type_id
        && after.index < before.index
    {
        return Err(ProofError::ProofMalformed);
    }
    Ok(entry)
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
    let wire = records.get(position).ok_or(ProofError::ProofMalformed)?;
    let type_id = record_type_id(*wire);
    let earlier_records = records.get(..position).ok_or(ProofError::ProofMalformed)?;
    for earlier in earlier_records.iter().rev() {
        if record_type_id(*earlier) != type_id {
            break;
        }
        let record = LeafRecord::decode(*earlier).map_err(proof::malformed)?;
        if record.zero_depth == tag && variant_name(&entry_of(leaves, *earlier)?) == name {
            return Err(ProofError::DuplicateLeaf);
        }
    }
    Ok(name)
}

/// Returns the leaf a record locates.
fn entry_of(
    leaves: &[u8],
    wire: [u8; record::RECORD_BYTES],
) -> Result<LookupEntry<'_>, ProofError> {
    let record = LeafRecord::decode(wire).map_err(proof::malformed)?;
    wire::entry_at(leaves, record.offset).map_err(proof::malformed)
}

/// Returns the variant name of an enumeration leaf, or nothing for another leaf.
const fn variant_name<'bytes>(entry: &LookupEntry<'bytes>) -> &'bytes [u8] {
    match entry.type_def {
        ProofTypeDef::Enumeration(enumeration) => enumeration.name,
        ProofTypeDef::Composite(_)
        | ProofTypeDef::Sequence(_)
        | ProofTypeDef::Array { len: _, ty: _ }
        | ProofTypeDef::Tuple(_)
        | ProofTypeDef::BitSequence { num_bytes: _, order: _ } => &[],
    }
}

/// Returns the table once each group of records of one type is one leaf, or variants of one enum
/// with one path and distinct indexes, each with a valid definition.
fn validate_types<'bytes>(view: &LeafView<'bytes>) -> Result<LeafView<'bytes>, ProofError> {
    let mut group_start: usize = 0;
    // Bound: each pass advances `group_start` by at least 1 until `view.records.len()`.
    while let Some(wire) = view.records.get(group_start) {
        let type_id = record_type_id(*wire);
        let group_end = view.upper_bound(type_id).max(group_start.saturating_add(1));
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
    let first_wire = wires.next().ok_or(ProofError::ProofMalformed)?;
    let first = entry_of(view.leaves, *first_wire)?;
    let mut previous_index = match first.type_def {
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
    let _: ProofTypeDef<'_> = validate_type_def(view, &first.type_def)?;
    for wire in wires {
        let entry = entry_of(view.leaves, *wire)?;
        let ProofTypeDef::Enumeration(enumeration) = entry.type_def else {
            return Err(ProofError::DuplicateLeaf);
        };
        let same_path =
            entry.path.len() == first.path.len() && entry.path.bytes() == first.path.bytes();
        if !same_path || previous_index == Some(enumeration.index) {
            return Err(ProofError::DuplicateLeaf);
        }
        previous_index = Some(enumeration.index);
        let _: ProofTypeDef<'_> = validate_type_def(view, &entry.type_def)?;
    }
    Ok(group)
}

/// Returns the transaction extensions once no two share an identifier.
fn validate_extension_identifiers<'bytes>(
    extensions: &SignedExtensions<'bytes>,
) -> Result<SignedExtensions<'bytes>, ProofError> {
    let mut items = extensions.iter();
    // Bound: consumes one extension from `items` per pass until `items` ends.
    loop {
        let unread = items.bytes().len();
        let Some(extension) = items.next() else { return Ok(*extensions) };
        let identifier = extension.map_err(proof::malformed)?.identifier;
        let mut earlier = extensions.iter();
        // Bound: consumes one earlier extension per pass while unread bytes exceed `unread`.
        while earlier.bytes().len() > unread {
            let Some(item) = earlier.next() else { return Err(ProofError::ProofMalformed) };
            if item.map_err(proof::malformed)?.identifier == identifier {
                return Err(ProofError::DuplicateExtensionIdentifier);
            }
        }
    }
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
/// value nests, one level of the type graph per pass.
fn initialize_zero_depths(
    leaves: &[u8],
    synthetic_start: u32,
    records: &mut [[u8; record::RECORD_BYTES]],
) -> Result<(), ProofError> {
    for _ in 0..=depth::MAX_TYPE_NESTING {
        let mut changed = false;
        for position in 0..records.len() {
            let wire = records.get(position).ok_or(ProofError::ProofMalformed)?;
            let record = LeafRecord::decode(*wire).map_err(proof::malformed)?;
            if record.zero_depth != 0 {
                continue;
            }
            let entry = wire::entry_at(leaves, record.offset).map_err(proof::malformed)?;
            let Some(depth) = zero_depth_of_leaf(records, synthetic_start, &entry)? else {
                continue;
            };
            let slot = records.get_mut(position).ok_or(ProofError::ProofMalformed)?;
            record::store_zero_depth(depth, slot);
            changed = true;
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

/// Returns the zero depth of a composite, tuple or array leaf whose children are known to be
/// zero-sized, or `None` when it is not known yet or not zero-sized.
fn zero_depth_of_leaf(
    records: &[[u8; record::RECORD_BYTES]],
    synthetic_start: u32,
    entry: &LookupEntry<'_>,
) -> Result<Option<u8>, ProofError> {
    let mut scan = ZeroScan { records, synthetic_start, deepest: 0 };
    let complete = match entry.type_def {
        ProofTypeDef::Tuple(items) => {
            let mut complete = true;
            for item in &items {
                if !scan.child(item.map_err(proof::malformed)?)? {
                    complete = false;
                    break;
                }
            }
            complete
        }
        ProofTypeDef::Composite(fields) => {
            let mut complete = true;
            for field in &fields {
                if !scan.child(field.map_err(proof::malformed)?.ty)? {
                    complete = false;
                    break;
                }
            }
            complete
        }
        ProofTypeDef::Array { len: 0, ty: _ } => true,
        ProofTypeDef::Array { len: _, ty } => scan.child(ty)?,
        ProofTypeDef::Enumeration(_)
        | ProofTypeDef::Sequence(_)
        | ProofTypeDef::BitSequence { num_bytes: _, order: _ } => return Ok(None),
    };
    if !complete {
        return Ok(None);
    }
    Ok(Some(scan.deepest.checked_add(1).ok_or(ProofError::ProofMalformed)?))
}

/// Returns the zero depth of `id` among `records` and the synthetic types from
/// `synthetic_start`.
fn zero_depth_in(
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
    let position = records.partition_point(|wire| record_type_id(*wire) < id.get());
    let wire = records.get(position).ok_or(QueryError::UnknownType)?;
    let Ok(record) = LeafRecord::decode(*wire) else { return Err(QueryError::Malformed) };
    if record.type_id != id.get() {
        return Err(QueryError::UnknownType);
    }
    Ok(record.zero_depth)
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
            *slot = LeafRecord { type_id: entry.type_id, offset, zero_depth: 0 }.to_wire();
            offset += entry.encoded.len();
        }
        let table = LeafView { leaves: &ZERO_FACTS, records: &records, synthetic_start: 7 };
        for entry in &leaves {
            let definition = entry.unwrap().type_def;
            assert_eq!(validate_type_def(&table, &definition), Ok(definition));
        }
        assert_eq!(initialize_zero_depths(&ZERO_FACTS, 7, &mut records), Ok(()));
        let depths: Vec<u8> =
            records.iter().map(|wire| LeafRecord::decode(*wire).unwrap().zero_depth).collect();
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
            assert_eq!(synthetic::base(&proof), Err(ProofError::ProofMalformed));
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
            assert_eq!(synthetic::base(&proof), Err(ProofError::ProofMalformed));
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
}
