//! The signing transaction exports.
//!
//! A proof transaction is bound to its signer, its mortality and its call preimages in caller
//! workspace; it writes its signing message, and its signed extrinsic in place once a signature
//! verifies.
//!
//! The workspace holds the handle, then a 20-byte record per call preimage relation, then each
//! retained preimage (the address of its proof value handle and its call hash), then each
//! preimage's proof value, and last the staging bytes of the extension values. The handle holds
//! its own address, the proof transaction handle's address and integers; each call rebuilds the
//! proof transaction and checks the records against it.

use core::mem::offset_of;
use core::ptr::{self, NonNull};
use core::slice;

use crypto::{hash, ss58};
use metadata::proof::transaction::Transaction;
use metadata::proof::verified::Verified;
use metadata::proof::verify::LeafView;
use metadata::registry;
use runtime::extrinsic::encoding::SignedEncoding;
use runtime::extrinsic::message::Payload;
use subtensor::call_preimage::{self, Relation};
use subtensor::signing_transaction::MortalHeader;

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::EcdsaSignature;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::sr25519::Sr25519Signature;
use crate::metadata::handle::{
    self, AdmittedProofTransaction, ProofTransaction, ProofTransactionRetention,
};
use crate::range::{Extent, Range, Separated, SingleCheck};
use crate::slice::{MutSlice, Scratch, Slice, SliceSlice};
use crate::status::Status;

pub(crate) mod encode;
pub mod falcon;
pub mod hashed;
mod init;
pub mod mldsa;
pub mod profile;
pub(crate) mod status;
mod view;

/// Alignment of a signing transaction workspace and of nonempty proof scratch, as the header's
/// Alignment returned by `bittensor_metal_subtensor_signing_transaction_workspace_align`.
pub const SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT: usize = align_of::<u64>();

/// Bytes the handle takes at the start of a workspace, rounded up to the workspace alignment.
pub(crate) const TRANSACTION_END: usize = size_of::<SigningHandle>();

/// Alignment of each retained preimage and proof value in the workspace.
const PREIMAGE_ALIGNMENT: usize = align_of::<usize>();

/// Bytes of a retained preimage record.
const RETAINED_BYTES: usize = size_of::<RetainedPreimage>();

/// Word offset of `has_preimage` inside a 20-byte relation record.
const RELATION_HAS_PREIMAGE_WORD: usize = 3;

/// Word offset of `preimage_index` inside a 20-byte relation record.
const RELATION_PREIMAGE_INDEX_WORD: usize = 4;

/// Number of `u32` words in a 20-byte relation record.
const RELATION_WORDS: usize = call_preimage::RELATION_BYTES / size_of::<u32>();

/// Number of pointer-sized words in a retained preimage record.
const RETAINED_WORDS: usize = RETAINED_BYTES / size_of::<*const u8>();

/// The mortality byte of an immortal transaction.
const IMMORTAL: u8 = 0;

/// The mortality byte of a mortal transaction.
const MORTAL: u8 = 1;

/// `BITTENSOR_METAL_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL`.
const MORTALITY_MORTAL: u8 = 1;

/// The handle's flag while no Shield transaction holds it.
const AVAILABLE: u8 = 1;

/// The tags a handle keeps: the address and each signature scheme.
const ENCODING_TAGS: usize = 4;

/// Bytes of the handle ahead of its tail: two `u64`, ten words, two 32-byte values, the four
/// tags and two flags.
const HANDLE_FIELDS: usize =
    2 * size_of::<u64>() + 10 * size_of::<usize>() + 2 * ss58::ACCOUNT_ID_BYTES + ENCODING_TAGS + 2;

/// Bytes after the handle's last field up to its alignment, kept zero.
const HANDLE_TAIL: usize =
    (align_of::<u64>() - HANDLE_FIELDS % align_of::<u64>()) % align_of::<u64>();

/// Bytes between a mortality view's kind and its mortal fields, kept zero.
const VIEW_GAP: usize = align_of::<u64>() - size_of::<u8>();

/// The header's `BittensorMetalSubtensorSigningTransaction`, which C knows only by its address.
#[derive(Debug)]
#[repr(C)]
pub struct SigningTransaction {
    /// No byte C may read.
    opaque: [u8; 0],
}

/// The header's `BittensorMetalSubtensorSigningTransactionMeasurement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SigningTransactionMeasurement {
    /// Bytes of workspace.
    pub workspace: usize,
    /// Bytes of proof scratch.
    pub scratch: usize,
    /// Bytes of the signed extrinsic with an ed25519 signature.
    pub signed_extrinsic_ed25519: usize,
    /// Bytes of the signed extrinsic with an sr25519 signature.
    pub signed_extrinsic_sr25519: usize,
    /// Bytes of the signed extrinsic with an ECDSA signature.
    pub signed_extrinsic_ecdsa: usize,
}

/// The header's `BittensorMetalSubtensorCallPreimageInput`: a proof value envelope and the
/// call it proves.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CallPreimageInput {
    /// The proof value envelope.
    pub envelope: Slice,
    /// The call.
    pub call: Slice,
}

/// The header's `BittensorMetalSubtensorCallPreimageInputSlice`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CallPreimageInputSlice {
    /// The first input.
    pub ptr: *const CallPreimageInput,
    /// Number of inputs.
    pub len: usize,
}

/// The mortal fields of `BittensorMetalSubtensorSigningTransactionMortalityView`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MortalView {
    /// The header.
    pub encoded_header: Slice,
    /// The header's digest.
    pub encoded_digest: Slice,
    /// The header's BLAKE2b-256.
    pub block_hash: [u8; hash::BLAKE2_256_BYTES],
    /// The parent hash.
    pub parent_hash: [u8; hash::BLAKE2_256_BYTES],
    /// The state root.
    pub state_root: [u8; hash::BLAKE2_256_BYTES],
    /// The extrinsics root.
    pub extrinsics_root: [u8; hash::BLAKE2_256_BYTES],
    /// The block number, the era's birth.
    pub number: u64,
    /// The era's period.
    pub period: u64,
    /// The first block the transaction is no longer valid in.
    pub death_exclusive: u64,
}

/// The header's `BittensorMetalSubtensorSigningTransactionMortalityView`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MortalityView {
    /// `BITTENSOR_METAL_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_*`.
    pub kind: u8,
    /// Zero.
    pub gap: [u8; VIEW_GAP],
    /// The mortal fields, zero for an immortal transaction.
    pub mortal: MortalView,
}

const _: () = assert!(
    size_of::<SigningTransaction>() == 0
        && size_of::<SigningTransactionMeasurement>() == 5 * size_of::<usize>()
        && size_of::<CallPreimageInput>() == 2 * size_of::<Slice>()
        && size_of::<CallPreimageInputSlice>() == size_of::<Slice>()
        && size_of::<MortalView>() == 4 * size_of::<usize>() + 4 * 32 + 3 * size_of::<u64>()
        && size_of::<MortalityView>() == align_of::<u64>() + size_of::<MortalView>(),
    "the signing transaction carriers have the header's layout with no padding",
);

/// The handle at the start of a signing transaction workspace.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct SigningHandle {
    /// The block number of a mortal transaction.
    number: u64,
    /// The era's period of a mortal transaction.
    period: u64,
    /// The handle's own address, which a moved or forged handle does not hold.
    address: *const u8,
    /// Bytes of the workspace the transaction took, the handle included.
    workspace_len: usize,
    /// The proof transaction handle.
    transaction: *const u8,
    /// The header of a mortal transaction, null for an immortal one.
    encoded_header: *const u8,
    /// Bytes of the header.
    encoded_header_len: usize,
    /// The offset of the header's digest.
    digest_offset: usize,
    /// Number of relation records.
    relation_count: usize,
    /// Number of retained preimages.
    input_count: usize,
    /// The offset of the first retained preimage in the workspace.
    input_offset: usize,
    /// The offset of the extension staging bytes, which end the workspace.
    staging_offset: usize,
    /// The header's BLAKE2b-256.
    block_hash: [u8; hash::BLAKE2_256_BYTES],
    /// The signer.
    account: [u8; ss58::ACCOUNT_ID_BYTES],
    /// The tags of the address and of each signature: address, ed25519, sr25519, ECDSA.
    encoding: [u8; ENCODING_TAGS],
    /// [`IMMORTAL`] or [`MORTAL`].
    mortality: u8,
    /// [`AVAILABLE`] while no Shield transaction holds the signing transaction.
    available: u8,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; HANDLE_TAIL],
}

const _: () = assert!(
    size_of::<SigningHandle>() == HANDLE_FIELDS + HANDLE_TAIL
        && size_of::<SigningHandle>() <= TRANSACTION_END
        && TRANSACTION_END.is_multiple_of(SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT)
        && align_of::<SigningHandle>() <= SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT,
    "a signing transaction handle fits TRANSACTION_END with no padding",
);

const _: () = assert!(
    size_of::<RetainedPreimage>() == size_of::<usize>() + call_preimage::CALL_HASH_BYTES
        && align_of::<RetainedPreimage>() <= PREIMAGE_ALIGNMENT,
    "a retained preimage fits PREIMAGE_ALIGNMENT with no padding",
);

/// A signing transaction handle a call has admitted, with the proof transaction it holds. The
/// handle stays in the caller's workspace and is read there.
#[derive(Debug)]
pub(crate) struct AdmittedSigning {
    /// The handle's address.
    address: NonNull<u8>,
}

impl SigningHandle {
    /// Returns the address of the proof transaction handle. The caller stores it as an address,
    /// so it takes the provenance exposed there: a forged address reaches the handle checks.
    fn transaction(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.transaction.addr())
    }

    /// Returns the mortal header record, or `None` for an immortal transaction.
    const fn mortal(&self) -> Option<MortalHeader> {
        if self.mortality == MORTAL {
            Some(MortalHeader {
                block_hash: self.block_hash,
                digest_offset: self.digest_offset,
                number: self.number,
                period: self.period,
            })
        } else {
            None
        }
    }

    /// The header bytes the handle borrows.
    const fn header(&self) -> Slice {
        Slice { ptr: self.encoded_header, len: self.encoded_header_len }
    }

    /// The tags of the address and signatures.
    const fn encoding(&self) -> SignedEncoding {
        let [address, ed25519, sr25519, ecdsa] = self.encoding;
        SignedEncoding { address, ed25519, sr25519, ecdsa }
    }
}

impl AdmittedSigning {
    /// Reconstructs an admitted signing transaction from a non-null handle address already
    /// verified by the caller.
    ///
    /// # Safety
    ///
    /// `address` is non-null and addresses a verified [`SigningHandle`].
    pub(crate) const unsafe fn from_verified(address: *const u8) -> Self {
        // SAFETY: the caller guarantees `address` is non-null and addresses a verified handle.
        Self { address: unsafe { NonNull::new_unchecked(address.cast_mut()) } }
    }

    /// Returns the handle's address.
    pub(crate) const fn address(&self) -> NonNull<u8> {
        self.address
    }

    /// Returns the number of relations.
    pub(crate) const fn relation_count(&self) -> usize {
        self.handle().relation_count
    }

    /// The workspace, which no writable buffer of a call may overlap.
    pub(crate) fn workspace(&self) -> Extent {
        Extent::elements(self.address.as_ptr().cast_const(), self.handle().workspace_len)
    }

    /// Reads the relation record at `index`, which [`locate`] found inside the workspace.
    ///
    /// # Errors
    ///
    /// [`Status::InvalidArgument`] when `index` is past the records or the record's presence
    /// word is neither zero nor one.
    pub(crate) fn relation(&self, index: usize) -> Result<Relation, Status> {
        if index >= self.handle().relation_count {
            return Err(Status::InvalidArgument);
        }
        let offset =
            index.saturating_mul(call_preimage::RELATION_BYTES).saturating_add(TRANSACTION_END);
        let record = self.address.as_ptr().cast_const().wrapping_add(offset);
        // SAFETY: `locate` found every record inside the workspace, which the caller lends for
        // the call; every bit pattern is a record.
        let record = unsafe { record.cast::<[u8; call_preimage::RELATION_BYTES]>().read() };
        Relation::try_from_record(&record).ok_or(Status::InvalidArgument)
    }

    /// Admits the proof value of the preimage `relation` names.
    ///
    /// # Errors
    ///
    /// [`Status::InvalidArgument`] when the relation has no preimage, and the errors of the proof
    /// value's admission.
    ///
    /// # Safety
    ///
    /// The workspace stays as the init export left it.
    pub(crate) unsafe fn preimage(
        &self,
        relation: &Relation,
    ) -> Result<handle::AdmittedProofValueCursor, Status> {
        let index = relation.preimage_index.ok_or(Status::InvalidArgument)?;
        let retained_ptr = self.retained_value(u32_to_usize(index))?;
        let value = ptr::with_exposed_provenance::<u8>(retained_ptr.addr());
        // SAFETY: the init export wrote a proof value handle at the address, which the caller
        // guarantees stays.
        unsafe { handle::admit_proof_value(NonNull::new(value.cast_mut()).map(NonNull::cast)) }
    }

    /// Reconstructs the already-admitted proof value of the preimage `relation` names after
    /// `separate_from_slices` has verified every retained preimage handle via
    /// [`handle::admit_proof_value`].
    ///
    /// # Safety
    ///
    /// The caller has already run [`Self::separate_from_slices`] on this signing transaction, and
    /// the workspace stays as init left it.
    pub(crate) unsafe fn preimage_admitted(
        &self,
        relation: &Relation,
    ) -> Result<handle::AdmittedProofValueCursor, Status> {
        let index = relation.preimage_index.ok_or(Status::InvalidArgument)?;
        let retained_ptr = self.retained_value(u32_to_usize(index))?;
        let value = ptr::with_exposed_provenance::<u8>(retained_ptr.addr());
        // SAFETY: `separate_from_slices` verified every `0..input_count` retained preimage handle
        // via `handle::admit_proof_value`, guaranteeing `value` is non-null and valid.
        Ok(unsafe { handle::AdmittedProofValueCursor::from_verified(value) })
    }

    /// Checks the records and separates `writable` from every range the transaction retains.
    ///
    /// # Safety
    ///
    /// The workspace stays readable.
    #[inline]
    pub(crate) unsafe fn separate_from<const WRITABLE: usize>(
        &self,
        writable: [Extent; WRITABLE],
    ) -> Result<Separated, Status> {
        // SAFETY: the caller's guarantee passes on.
        unsafe { self.separate_from_slices(&writable, None) }
    }

    /// Checks the records and separates `writable` slices from every range the transaction
    /// retains, reusing `already_validated` when the caller validated `writable` before locating.
    ///
    /// # Safety
    ///
    /// As [`Self::separate_from`].
    // reason: one slice implementation checks all 7 retained extents in a single pass per
    // writable buffer and keeps preimage separation out of line on Cortex-M33 (PR1/PR2/PR3).
    #[inline(never)]
    pub(crate) unsafe fn separate_from_slices(
        &self,
        writable: &[Extent],
        already_validated: Option<Separated>,
    ) -> Result<Separated, Status> {
        let input_count = self.validated_input_count()?;
        let separated = if let [only] = writable {
            let check = SingleCheck::new(*only).map_err(Status::ranges)?;
            let check = self.proof_transaction().check_single(&check).map_err(Status::ranges)?;
            check
                .without(self.workspace())
                .and_then(|next| next.without(self.handle().header().extent()))
                .map(SingleCheck::finish)
                .map_err(Status::ranges)?
        } else {
            let separated = match already_validated {
                Some(evidence) => evidence,
                None => admission::validate_writable(writable)?,
            };
            let separated = self.proof_transaction().separate_retained(writable, separated)?;
            let separated = admission::check_one_borrowed(writable, self.workspace(), separated)?;
            admission::check_one_borrowed(writable, self.handle().header().extent(), separated)?
        };
        if input_count != 0 {
            // SAFETY: the caller's guarantee passes on.
            return unsafe { self.separate_preimages(writable, input_count, separated) };
        }
        Ok(separated)
    }

    /// Rebuilds the compact leaf resolver of the proof transaction without reopening
    /// [`Transaction`].
    ///
    /// # Safety
    ///
    /// The proof transaction and its workspace stay as their init export left them.
    pub(crate) unsafe fn leaf_view<'call>(&self) -> Result<LeafView<'call>, Status> {
        // SAFETY: the caller's guarantee passes on.
        unsafe { self.proof_transaction().leaf_view() }
    }

    /// The proof transaction's verification record.
    pub(crate) fn verified(&self) -> &Verified {
        // SAFETY: `locate` verified `handle.transaction` addresses a non-null proof transaction
        // handle.
        let address = unsafe { NonNull::new_unchecked(self.handle().transaction().cast_mut()) };
        // SAFETY: the proof transaction handle is readable and lives for the call.
        let proof = unsafe { address.cast::<handle::ProofTransactionHandle>().as_ref() };
        proof.verified()
    }

    /// The number of transaction extensions recorded on the proof transaction.
    pub(crate) fn extension_count(&self) -> u32 {
        self.proof_transaction().extension_count()
    }

    /// Rebuilds the proof transaction.
    ///
    /// # Safety
    ///
    /// The proof transaction and the bytes it borrows stay as their init export left them.
    pub(crate) unsafe fn transaction<'call>(&self) -> Result<Transaction<'call>, Status> {
        // SAFETY: the caller's guarantee passes on.
        unsafe { self.proof_transaction().transaction() }
    }

    /// Returns the call, extension and implicit slices directly from the proof transaction handle
    /// without reopening the proof.
    ///
    /// # Safety
    ///
    /// The call, extension and implicit bytes stay readable and unchanged.
    pub(crate) unsafe fn payload<'call>(&self) -> Result<Payload<'call>, Status> {
        let bound = self.proof_transaction();
        // SAFETY: the caller guarantees the call stays readable and unchanged.
        let call = unsafe { admission::input(bound.call()) }?;
        // SAFETY: as for the call.
        let extension = unsafe { admission::input(bound.extension()) }?;
        // SAFETY: as for the call.
        let implicit = unsafe { admission::input(bound.implicit()) }?;
        Ok(Payload { call, extension, implicit })
    }

    /// The call the proof transaction borrows.
    pub(crate) fn call(&self) -> Slice {
        self.proof_transaction().call()
    }

    /// The extension values the proof transaction borrows.
    pub(crate) fn extension(&self) -> Slice {
        self.proof_transaction().extension()
    }

    /// The call type recorded on the proof transaction.
    pub(crate) fn call_ty(&self) -> registry::TypeId {
        self.proof_transaction().call_ty()
    }

    /// Returns the signer.
    pub(crate) const fn account(&self) -> [u8; ss58::ACCOUNT_ID_BYTES] {
        self.handle().account
    }

    /// Borrows the signer bytes directly inside the handle.
    pub(crate) const fn account_bytes(&self) -> &[u8; ss58::ACCOUNT_ID_BYTES] {
        &self.handle().account
    }

    /// Returns the tags of the address and signatures.
    pub(crate) const fn encoding(&self) -> SignedEncoding {
        self.handle().encoding()
    }

    /// Returns the mortal header record, or `None` for an immortal transaction.
    pub(crate) const fn mortal_header(&self) -> Option<MortalHeader> {
        self.handle().mortal()
    }

    /// Returns whether no Shield transaction holds the signing transaction.
    pub(crate) const fn is_available(&self) -> bool {
        self.handle().available == AVAILABLE
    }

    /// The proof the proof transaction borrows.
    pub(crate) fn proof(&self) -> Slice {
        self.proof_transaction().proof()
    }

    /// The proof transaction's workspace.
    pub(crate) fn proof_workspace(&self) -> Extent {
        self.proof_transaction().workspace()
    }

    /// Marks the signing transaction as held by a Shield transaction.
    ///
    /// # Safety
    ///
    /// The workspace is writable, and no reference to the handle's bytes is live.
    pub(crate) const unsafe fn hold(&self) {
        let available = self.address.as_ptr().wrapping_add(offset_of!(SigningHandle, available));
        // SAFETY: `locate` found the handle inside the workspace; the caller guarantees the byte
        // is writable and unborrowed.
        unsafe { available.write(0) };
    }

    /// Marks the proof transaction consumed, as the final write of a Shield transaction does.
    ///
    /// # Safety
    ///
    /// The proof transaction's workspace is writable, and no borrow of the transaction is used
    /// after this point.
    pub(crate) unsafe fn consume(self) {
        // SAFETY: `locate` verified `handle.transaction` addresses a retained proof transaction.
        let retained =
            unsafe { ProofTransactionRetention::from_verified(self.handle().transaction()) };
        // SAFETY: the caller's guarantee passes on.
        unsafe { retained.consume() };
    }

    /// Reads and admits the proof value handle recorded at `record`.
    ///
    /// # Safety
    ///
    /// `record` points to a retained preimage inside a readable signing workspace.
    #[inline]
    unsafe fn admit_retained_preimage(
        record: *const *const u8,
    ) -> Result<handle::AdmittedProofValueCursor, Status> {
        // SAFETY: `locate` found every retained preimage inside the workspace at its alignment,
        // and `value` is the first field of `RetainedPreimage`.
        let retained_ptr = unsafe { record.read() };
        let value = ptr::with_exposed_provenance::<u8>(retained_ptr.addr());
        // SAFETY: the init export wrote a proof value handle at the address, inside the
        // workspace the caller guarantees stays readable.
        unsafe { handle::admit_proof_value(NonNull::new(value.cast_mut()).map(NonNull::cast)) }
            .map_err(|_unreadable| Status::InvalidArgument)
    }

    /// The handle, in the workspace the caller lends.
    const fn handle(&self) -> &SigningHandle {
        // SAFETY: `locate` found the handle aligned in the workspace, which the caller lends
        // for the call; every field takes every bit pattern, and the one write to the handle,
        // `hold`, goes through the address while no reference from here is live.
        unsafe { self.address.cast::<SigningHandle>().as_ref() }
    }

    /// Returns the retained proof transaction recorded in the handle.
    fn proof_transaction(&self) -> AdmittedProofTransaction {
        // SAFETY: `locate` verified `handle.transaction` addresses a retained proof transaction.
        unsafe { AdmittedProofTransaction::from_verified(self.handle().transaction()) }
    }

    /// Reads the proof value handle address of the retained preimage at `index` without copying
    /// its 32-byte call hash.
    fn retained_value(&self, index: usize) -> Result<*const u8, Status> {
        if index >= self.handle().input_count {
            return Err(Status::InvalidArgument);
        }
        let offset =
            index.saturating_mul(RETAINED_BYTES).saturating_add(self.handle().input_offset);
        let record = NonNull::new(self.address.as_ptr().wrapping_add(offset))
            .ok_or(Status::InvalidArgument)?
            .cast::<*const u8>();
        // SAFETY: `locate` found every retained preimage inside the workspace at its alignment,
        // and `value` is the first field of `RetainedPreimage`.
        Ok(unsafe { record.read() })
    }

    /// Checks that every relation record is readable and names an in-bounds preimage, returning
    /// the validated preimage count.
    fn validated_input_count(&self) -> Result<usize, Status> {
        const {
            assert!(
                TRANSACTION_END.is_multiple_of(size_of::<u32>())
                    && call_preimage::RELATION_BYTES == RELATION_WORDS * size_of::<u32>()
                    && align_of::<SigningHandle>() >= align_of::<u32>(),
                "relation records are 4-byte-aligned inside the signing workspace",
            );
        }
        let input_count = self.handle().input_count;
        let mut record = self
            .address
            .cast::<SigningHandle>()
            .as_ptr()
            .cast_const()
            .cast::<u32>()
            .wrapping_add(TRANSACTION_END / size_of::<u32>());
        for _ in 0..self.handle().relation_count {
            // SAFETY: `locate` found every 20-byte relation record inside the workspace, aligned
            // to 4 bytes; word 3 holds `has_preimage` (0 or 1).
            let has_preimage =
                u32::from_le(unsafe { record.wrapping_add(RELATION_HAS_PREIMAGE_WORD).read() });
            match has_preimage {
                0 => {}
                1 => {
                    // SAFETY: as above; word 4 holds `preimage_index`.
                    let preimage_index = u32::from_le(unsafe {
                        record.wrapping_add(RELATION_PREIMAGE_INDEX_WORD).read()
                    });
                    if u32_to_usize(preimage_index) >= input_count {
                        return Err(Status::InvalidArgument);
                    }
                }
                _ => return Err(Status::InvalidArgument),
            }
            record = record.wrapping_add(RELATION_WORDS);
        }
        Ok(input_count)
    }

    /// Checks `writable` against every retained preimage's encoded and envelope extents.
    ///
    /// # Safety
    ///
    /// As [`Self::separate_from`].
    // reason: keeps preimage admission and `[Extent; 3]` out of `separate_from_slices`'s stack
    // frame on calls without preimages (Cortex-M33 PR2).
    #[inline(never)]
    unsafe fn separate_preimages(
        &self,
        writable: &[Extent],
        input_count: usize,
        mut separated: Separated,
    ) -> Result<Separated, Status> {
        const {
            assert!(
                PREIMAGE_ALIGNMENT == size_of::<*const u8>()
                    && RETAINED_BYTES == RETAINED_WORDS * size_of::<*const u8>()
                    && align_of::<SigningHandle>() >= align_of::<*const u8>(),
                "retained preimages are pointer-aligned inside the signing workspace",
            );
        }
        let mut record = self
            .address
            .cast::<SigningHandle>()
            .as_ptr()
            .cast_const()
            .cast::<*const u8>()
            .wrapping_add(self.handle().input_offset / size_of::<*const u8>());
        if let [only] = writable {
            let mut check = SingleCheck::new(*only).map_err(Status::ranges)?;
            for _ in 0..input_count {
                // SAFETY: `record` addresses an in-bounds retained preimage.
                let value = unsafe { Self::admit_retained_preimage(record) }?;
                record = record.wrapping_add(RETAINED_WORDS);
                check = check
                    .without(value.encoded().extent())
                    .and_then(|next| next.without(value.envelope().extent()))
                    .map_err(Status::ranges)?;
            }
            return Ok(check.finish());
        }
        for _ in 0..input_count {
            // SAFETY: `record` addresses an in-bounds retained preimage.
            let value = unsafe { Self::admit_retained_preimage(record) }?;
            record = record.wrapping_add(RETAINED_WORDS);
            separated = admission::check_borrowed_slices(
                writable,
                &[value.encoded().extent(), value.envelope().extent()],
                separated,
            )?;
        }
        Ok(separated)
    }

    /// Returns the mortal header record, or `None` for an immortal transaction.
    const fn mortal(&self) -> Option<MortalHeader> {
        self.handle().mortal()
    }

    /// The extension staging bytes that end the workspace.
    ///
    /// # Safety
    ///
    /// The workspace is writable, and no other reference to its staging bytes is live.
    const unsafe fn staging<'call>(&self) -> &'call mut [u8] {
        let start = self.address.as_ptr().wrapping_add(self.handle().staging_offset);
        let len = self.handle().workspace_len.saturating_sub(self.handle().staging_offset);
        // SAFETY: `locate` found the staging bytes inside the workspace; the caller guarantees
        // they are writable and unborrowed.
        unsafe { slice::from_raw_parts_mut(start, len) }
    }
}

/// The header's `BittensorMetalSubtensorSigningTransactionInput`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SigningTransactionInput {
    /// The signer.
    pub account: AccountId32,
    /// The header of a mortal transaction.
    pub encoded_header: Slice,
    /// The proof nodes of `System::LastRuntimeUpgrade`.
    pub last_runtime_upgrade_proof_nodes: SliceSlice,
    /// The call preimages.
    pub preimage_calls: CallPreimageInputSlice,
}

const _: () = assert!(
    size_of::<SigningTransactionInput>()
        == size_of::<AccountId32>()
            + size_of::<Slice>()
            + size_of::<SliceSlice>()
            + size_of::<CallPreimageInputSlice>()
        && align_of::<SigningTransactionInput>() == align_of::<usize>(),
    "BittensorMetalSubtensorSigningTransactionInput layout",
);

/// The buffers an init call writes.
#[derive(Debug, Clone, Copy)]
struct Writable {
    /// Scratch for the proof nodes' index.
    proof_scratch: Scratch,
    /// The workspace.
    workspace: MutSlice,
    /// Where the measurement goes.
    out_measurement: Option<NonNull<SigningTransactionMeasurement>>,
    /// Where the signing transaction's address goes.
    out_signing_transaction: Option<NonNull<Option<NonNull<SigningTransaction>>>>,
}

/// A retained preimage: the address of its proof value handle and its call hash.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct RetainedPreimage {
    /// The proof value handle.
    value: *const u8,
    /// The BLAKE2b-256 of the call.
    call_hash: [u8; call_preimage::CALL_HASH_BYTES],
}

/// Returns the workspace alignment of a signing transaction.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_subtensor_signing_transaction_workspace_align() -> usize {
    SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT
}

/// Binds the available proof transaction `transaction` to `input` in `workspace`.
///
/// The binding verifies the mortality and the preimages of the call, retains the proof
/// transaction, and writes the signing transaction's address to `out_signing_transaction` and
/// what it took to `out_measurement`.
///
/// When `out_signing_transaction` is null, or the workspace is too small, only
/// `out_measurement` is written and the status is
/// `BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE`.
///
/// # Safety
///
/// `transaction`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_transaction_init` filled; `input`, when not null and aligned,
/// is readable along with every slice it describes; `proof_scratch` and `workspace` describe
/// writable bytes; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_init(
    transaction: Option<NonNull<ProofTransaction>>,
    input: Option<NonNull<SigningTransactionInput>>,
    proof_scratch: Scratch,
    workspace: MutSlice,
    output_measurement: Option<NonNull<SigningTransactionMeasurement>>,
    output_signing_transaction: Option<NonNull<Option<NonNull<SigningTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        init::init(
            transaction,
            input,
            &Writable {
                proof_scratch,
                workspace,
                out_measurement: output_measurement,
                out_signing_transaction: output_signing_transaction,
            },
        )
    })
}

/// Writes the mortality of `transaction` to `out_mortality`.
///
/// # Safety
///
/// `transaction`, when not null and aligned, addresses a signing transaction the init export
/// wrote, whose buffers are unchanged; `out_mortality`, when not null and aligned, is valid for
/// a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_mortality_view(
    transaction: Option<NonNull<SigningTransaction>>,
    out_mortality: Option<NonNull<MortalityView>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { view::mortality(transaction, out_mortality) })
}

/// Writes the signer of `transaction` to `out_account`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_mortality_view`]; `out_account`, when not
/// null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_account(
    transaction: Option<NonNull<SigningTransaction>>,
    out_account: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { view::account_of(transaction, out_account) })
}

/// Writes the signing message of `transaction` to `out`, and its length to `out_written`, also
/// when `out` is too small.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_mortality_view`]; `out` describes writable
/// bytes; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_signing_message_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode::signing_message(transaction, output, out_written) })
}

/// Writes the signed extrinsic of `transaction` with an ed25519 `signature` to `out`.
///
/// The signature must verify over the signing message for the signer. `out` may hold the call,
/// the extension values, the header and the preimages. The transaction is consumed.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_signing_message_encode`]; `signature`, when
/// not null, is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signature: Option<NonNull<Ed25519Signature>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode::signed_extrinsic(transaction, signature, output, out_written)
    })
}

/// As [`bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode`],
/// for an sr25519 signature.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signature: Option<NonNull<Sr25519Signature>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode::signed_extrinsic(transaction, signature, output, out_written)
    })
}

/// As [`bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode`],
/// for a recoverable ECDSA signature.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signature: Option<NonNull<EcdsaSignature>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode::signed_extrinsic(transaction, signature, output, out_written)
    })
}

/// Rounds `offset` up to the preimage alignment, or returns `None` when the result overflows.
const fn align_workspace_offset(offset: usize) -> Option<usize> {
    match offset.checked_add(PREIMAGE_ALIGNMENT - 1) {
        Some(rounded) => Some(rounded & !(PREIMAGE_ALIGNMENT - 1)),
        None => None,
    }
}

/// Admits a signing transaction handle with the writable and borrowed buffers of a call: the
/// writable buffers are separated first, then the handle and the proof transaction it holds are
/// admitted, then the buffers are separated from every range the transaction retains and from the
/// borrowed buffers.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a signing transaction the init export wrote.
#[inline]
pub(crate) unsafe fn admit_signing<const WRITABLE: usize, const BORROWED: usize>(
    carrier: Option<NonNull<SigningTransaction>>,
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<(AdmittedSigning, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    unsafe { admit_signing_slices(carrier, &writable, &borrowed) }
}

/// Admits a signing transaction handle with `writable` and `borrowed` slices.
///
/// # Safety
///
/// As [`admit_signing`].
#[inline]
pub(crate) unsafe fn admit_signing_slices(
    carrier: Option<NonNull<SigningTransaction>>,
    writable: &[Extent],
    borrowed: &[Extent],
) -> Result<(AdmittedSigning, Separated), Status> {
    let separated = if let [only] = writable {
        Some(SingleCheck::new(*only).map_err(Status::ranges)?.finish())
    } else {
        Some(admission::validate_writable(writable)?)
    };
    // SAFETY: the caller's guarantee passes on.
    let admitted_signing = unsafe { locate(carrier.map(NonNull::cast)) }?;
    // SAFETY: as above.
    let mut separated = unsafe { admitted_signing.separate_from_slices(writable, separated) }?;
    if !borrowed.is_empty() {
        separated = admission::check_borrowed_slices(writable, borrowed, separated)?;
    }
    Ok((admitted_signing, separated))
}

/// Admits a signing transaction handle: a null or misaligned pointer, a handle that does not hold
/// its own address or whose records do not fit its workspace, and a proof transaction no signing
/// transaction holds are invalid arguments; a consumed one is reported.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a signing transaction the init export wrote.
pub(crate) unsafe fn locate(carrier: Option<NonNull<u8>>) -> Result<AdmittedSigning, Status> {
    let address = carrier.ok_or(Status::InvalidArgument)?;
    if !address.addr().get().is_multiple_of(SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT)
        || Range::try_new(address.addr().get(), size_of::<SigningHandle>()).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the carrier is aligned and holds the handle's bytes; the caller guarantees they
    // are readable, and every field of the handle takes every bit pattern.
    let handle = unsafe { address.cast::<SigningHandle>().as_ref() };
    let spans_workspace = handle.workspace_len >= TRANSACTION_END
        && isize::try_from(handle.workspace_len).is_ok()
        && Range::try_new(address.addr().get(), handle.workspace_len).is_ok();
    if handle.address.addr() != address.addr().get() || !spans_workspace || !fits(handle) {
        return Err(Status::InvalidArgument);
    }
    let transaction = NonNull::new(handle.transaction().cast_mut()).map(NonNull::cast);
    // SAFETY: the init export stored the address of a proof transaction handle its init export
    // wrote, and its workspace stays readable.
    let _ = unsafe { handle::admit_retained_proof_transaction(transaction) }?;
    Ok(AdmittedSigning { address })
}

/// Whether a handle's mortality and records fit its workspace.
fn fits(handle: &SigningHandle) -> bool {
    match handle.mortality {
        IMMORTAL => {
            if !handle.encoded_header.is_null() || handle.encoded_header_len != 0 {
                return false;
            }
        }
        MORTAL => {
            if Range::try_new(handle.encoded_header.addr(), handle.encoded_header_len).is_err()
                || handle.digest_offset > handle.encoded_header_len
            {
                return false;
            }
        }
        _ => return false,
    }
    if !handle.input_offset.is_multiple_of(PREIMAGE_ALIGNMENT)
        || handle.staging_offset > handle.workspace_len
    {
        return false;
    }
    let Some(relations_end) = handle
        .relation_count
        .checked_mul(call_preimage::RELATION_BYTES)
        .and_then(|bytes| bytes.checked_add(TRANSACTION_END))
    else {
        return false;
    };
    if relations_end > handle.input_offset {
        return false;
    }
    let Some(inputs_end) = handle
        .input_count
        .checked_mul(RETAINED_BYTES)
        .and_then(|bytes| bytes.checked_add(handle.input_offset))
    else {
        return false;
    };
    inputs_end <= handle.staging_offset
}

/// Widens a `u32` to a `usize`; a target whose `usize` is narrower saturates.
pub(crate) fn u32_to_usize(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

#[cfg(test)]
pub(crate) mod tests;
