//! The address-bound handles at the start of a caller workspace: the metadata, the proof
//! transaction and the proof value.
//!
//! A handle holds its own address, the address its handle bytes end at, the addresses of the
//! bytes it borrows and the integers its metadata or proof was opened to; each call rebuilds the
//! views from them. Each handle type ends at its own size, so a handle of one type never holds
//! the end of another and is not admitted as one. Each handle uses a fixed ABI size per pointer
//! width, keeping table offsets, reported workspace sizes, and non-overlap ranges stable.

use core::mem::offset_of;
use core::ptr::NonNull;

use metadata::decode::open;
use metadata::decode::opened::Opened;
use metadata::proof::transaction::{Transaction, TransactionValues};
use metadata::proof::verified::Verified;
use metadata::proof::verify::LeafView;
use metadata::proof::{ProofError, parts};
use metadata::registry::TypeId;

use crate::admission;
use crate::range::{Extent, Range, RangesError, Separated, SingleCheck};
use crate::slice::Slice;
use crate::status::Status;

/// Bytes of the metadata handle header ahead of its tables.
pub const METADATA_HANDLE_BYTES: usize = size_of::<MetadataHandle>();

/// Bytes of the proof transaction handle header ahead of its owner byte.
pub const PROOF_TRANSACTION_HANDLE_BYTES: usize = size_of::<ProofTransactionHandle>();

/// Bytes of the proof value handle header ahead of its owner byte.
pub const PROOF_VALUE_HANDLE_BYTES: usize = size_of::<ProofValueHandle>();

const _: () = assert!(
    METADATA_HANDLE_BYTES != PROOF_TRANSACTION_HANDLE_BYTES
        && METADATA_HANDLE_BYTES != PROOF_VALUE_HANDLE_BYTES
        && PROOF_TRANSACTION_HANDLE_BYTES != PROOF_VALUE_HANDLE_BYTES,
    "each handle type ends at a distinct offset",
);

/// Alignment of every handle and of the workspace that holds it, as the header's
/// Alignment returned by `bittensor_metal_metadata*_workspace_align`.
pub const WORKSPACE_ALIGNMENT: usize = align_of::<usize>();

/// Ranges a metadata handle retains: the handle, the metadata bytes and the tables.
pub(crate) const METADATA_RETAINED: usize = 3;

/// Ranges a proof value handle retains: its workspace, the envelope and the value's encoding.
pub(crate) const PROOF_VALUE_RETAINED: usize = 3;

/// Bytes of the owner byte that follows a proof handle.
pub(crate) const OWNER_BYTES: usize = 1;

/// The owner byte of a proof whose values no cursor holds.
pub(crate) const AVAILABLE: u8 = 0;

/// The owner byte of a proof whose values a cursor holds.
const RETAINED: u8 = 1;

/// The owner byte of a proof whose values a cursor has consumed.
const CONSUMED: u8 = 2;

/// The header's `BittensorMetalMetadata`, which C knows only by its address.
#[derive(Debug)]
#[repr(C)]
pub struct Metadata {
    /// No byte C may read.
    opaque: [u8; 0],
}

/// The header's `BittensorMetalMetadataProofTransaction`, which C knows only by its address.
#[derive(Debug)]
#[repr(C)]
pub struct ProofTransaction {
    /// No byte C may read.
    opaque: [u8; 0],
}

/// The header's `BittensorMetalMetadataProofValueCursor`, which C knows only by its address.
#[derive(Debug)]
#[repr(C)]
pub struct ProofValueCursor {
    /// No byte C may read.
    opaque: [u8; 0],
}

const _: () = assert!(
    size_of::<Metadata>() == 0
        && size_of::<ProofTransaction>() == 0
        && size_of::<ProofValueCursor>() == 0,
    "C knows each handle only by its address",
);

/// The address-bound metadata handle stored at the start of its workspace.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct MetadataHandle {
    /// The handle's own address, which a moved or forged handle does not hold.
    address: *const u8,
    /// The first byte of the tables, [`METADATA_HANDLE_BYTES`] past the handle, which a handle
    /// of another type does not hold.
    tables: *const u8,
    /// Bytes of the workspace tables after the handle, recorded by init.
    table_bytes: usize,
    /// The metadata bytes.
    bytes: *const u8,
    /// Number of metadata bytes.
    bytes_len: usize,
    /// The opened metadata.
    opened: Opened,
}

const _: () = assert!(
    size_of::<MetadataHandle>() <= METADATA_HANDLE_BYTES
        && align_of::<MetadataHandle>() == WORKSPACE_ALIGNMENT,
    "a metadata handle fits METADATA_HANDLE_BYTES",
);

/// The address-bound proof transaction handle stored at the start of its workspace.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct ProofTransactionHandle {
    /// The handle's own address, which a moved or forged handle does not hold.
    address: *const u8,
    /// The owner byte, [`PROOF_TRANSACTION_HANDLE_BYTES`] past the handle, which a handle of
    /// another type does not hold.
    ownership: *const u8,
    /// Bytes of the workspace the transaction took, the handle included.
    workspace_len: usize,
    /// The proof.
    proof: Slice,
    /// The call.
    call: Slice,
    /// The explicit extension values.
    extension: Slice,
    /// The implicit extension values.
    implicit: Slice,
    /// The proof's verification.
    verified: Verified,
}

const _: () = assert!(
    size_of::<ProofTransactionHandle>() <= PROOF_TRANSACTION_HANDLE_BYTES
        && align_of::<ProofTransactionHandle>() == WORKSPACE_ALIGNMENT,
    "a proof transaction handle fits PROOF_TRANSACTION_HANDLE_BYTES",
);

/// The address-bound proof value handle stored at the start of its workspace.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct ProofValueHandle {
    /// The handle's own address, which a moved or forged handle does not hold.
    address: *const u8,
    /// The owner byte, [`PROOF_VALUE_HANDLE_BYTES`] past the handle, which a handle of another
    /// type does not hold.
    ownership: *const u8,
    /// Bytes of the workspace the value took, the handle included.
    workspace_len: usize,
    /// The envelope: the version, the root type and the proof.
    envelope: Slice,
    /// The value's encoding.
    encoded: Slice,
    /// The value's type.
    root_type_id: TypeId,
    /// Byte offset of the proof inside `envelope`, so reads skip re-decoding the envelope header.
    proof_offset: u32,
    /// The proof's verification.
    verified: Verified,
}

const _: () = assert!(
    size_of::<ProofValueHandle>()
        == 3 * size_of::<usize>()
            + 2 * size_of::<Slice>()
            + size_of::<TypeId>()
            + size_of::<u32>()
            + size_of::<Verified>()
        && size_of::<ProofValueHandle>() == PROOF_VALUE_HANDLE_BYTES
        && align_of::<ProofValueHandle>() == WORKSPACE_ALIGNMENT,
    "a proof value handle fits PROOF_VALUE_HANDLE_BYTES",
);

impl MetadataHandle {
    /// The handle at `address` of `metadata`, opened from `bytes` with `table_bytes` of tables.
    pub(crate) const fn new(
        address: *const u8,
        table_bytes: usize,
        bytes: &[u8],
        opened: &Opened,
    ) -> Self {
        Self {
            address,
            tables: address.wrapping_add(METADATA_HANDLE_BYTES),
            table_bytes,
            bytes: bytes.as_ptr(),
            bytes_len: bytes.len(),
            opened: *opened,
        }
    }
}

/// Writes `value` at `offset` bytes from `base` without assuming pointer alignment.
///
/// # Safety
///
/// `base.wrapping_add(offset)` is writable for `size_of::<T>()` bytes.
unsafe fn write_field<T>(base: *mut u8, offset: usize, value: T) {
    // SAFETY: the caller guarantees `base + offset` is writable for `T`.
    unsafe { base.wrapping_add(offset).cast::<T>().write_unaligned(value) };
}

impl ProofTransactionHandle {
    /// Zeroes and borrows the [`Verified`] field directly inside an aligned `head` slice so
    /// verification writes into the workspace without staging a 104-byte stack slot.
    ///
    /// # Safety
    ///
    /// `head` is aligned to [`WORKSPACE_ALIGNMENT`] and at least `size_of::<Self>()` bytes long.
    pub(crate) unsafe fn verified_slot_mut(head: &mut [u8]) -> &mut Verified {
        let handle = NonNull::from(head).cast::<Self>();
        // SAFETY: `head` is aligned for `Self` and at least `size_of::<Self>()` bytes long.
        let slot = unsafe { &raw mut (*handle.as_ptr()).verified };
        // SAFETY: zero bytes form a valid `Verified`.
        unsafe { slot.write_bytes(0, 1) };
        // SAFETY: `slot` is aligned, exclusively borrowed from `head`, and initialized.
        unsafe { &mut *slot }
    }

    /// Writes the header fields at `destination` in place, leaving `verified` intact where
    /// [`Self::verified_slot_mut`] already populated it.
    ///
    /// # Safety
    ///
    /// `destination` is aligned and writable for `size_of::<Self>()` bytes.
    pub(crate) unsafe fn write_header_at(
        destination: *mut u8,
        workspace_len: usize,
        values: &TransactionValues<'_>,
    ) {
        let address = destination.cast_const();
        // SAFETY: `destination` is writable for `Self`; every field offset lies within `Self`.
        unsafe { write_field(destination, offset_of!(Self, address), address) };
        // SAFETY: as above.
        unsafe {
            write_field(
                destination,
                offset_of!(Self, ownership),
                address.wrapping_add(PROOF_TRANSACTION_HANDLE_BYTES),
            );
        }
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, workspace_len), workspace_len) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, proof), lent(values.proof)) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, call), lent(values.call)) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, extension), lent(values.extension)) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, implicit), lent(values.implicit)) };
    }

    /// Returns the proof's verification record.
    pub(crate) const fn verified(&self) -> &Verified {
        &self.verified
    }
}

impl ProofValueHandle {
    /// Zeroes and borrows the [`Verified`] field directly inside an aligned `head` slice so
    /// verification writes into the workspace without staging a 104-byte stack slot.
    ///
    /// # Safety
    ///
    /// `head` is aligned to [`WORKSPACE_ALIGNMENT`] and at least `size_of::<Self>()` bytes long.
    pub(crate) unsafe fn verified_slot_mut(head: &mut [u8]) -> &mut Verified {
        let handle = NonNull::from(head).cast::<Self>();
        // SAFETY: `head` is aligned for `Self` and at least `size_of::<Self>()` bytes long.
        let slot = unsafe { &raw mut (*handle.as_ptr()).verified };
        // SAFETY: zero bytes form a valid `Verified`.
        unsafe { slot.write_bytes(0, 1) };
        // SAFETY: `slot` is aligned, exclusively borrowed from `head`, and initialized.
        unsafe { &mut *slot }
    }

    /// Writes the header fields at `destination` in place, leaving `verified` intact where
    /// [`Self::verified_slot_mut`] already populated it.
    ///
    /// # Safety
    ///
    /// `destination` is aligned and writable for `size_of::<Self>()` bytes.
    pub(crate) unsafe fn write_header_at(
        destination: *mut u8,
        workspace_len: usize,
        envelope: &[u8],
        proof_offset: u32,
        encoded: &[u8],
        root_type_id: TypeId,
    ) {
        let address = destination.cast_const();
        // SAFETY: `destination` is writable for `Self`; every field offset lies within `Self`.
        unsafe { write_field(destination, offset_of!(Self, address), address) };
        // SAFETY: as above.
        unsafe {
            write_field(
                destination,
                offset_of!(Self, ownership),
                address.wrapping_add(PROOF_VALUE_HANDLE_BYTES),
            );
        }
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, workspace_len), workspace_len) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, envelope), lent(envelope)) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, encoded), lent(encoded)) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, root_type_id), root_type_id) };
        // SAFETY: as above.
        unsafe { write_field(destination, offset_of!(Self, proof_offset), proof_offset) };
    }
}

/// A metadata handle a call has admitted. The handle stays in the caller's workspace and is
/// read there.
#[derive(Debug)]
pub(crate) struct AdmittedMetadata {
    /// The handle's address.
    address: NonNull<u8>,
}

impl AdmittedMetadata {
    /// Returns the handle's address, which a cursor over its values keeps.
    pub(crate) const fn address(&self) -> *const u8 {
        self.address.as_ptr().cast_const()
    }

    /// Checks a single writable extent against the handle, metadata bytes and tables inline.
    #[inline]
    pub(crate) fn check_single(&self, check: &SingleCheck) -> Result<SingleCheck, RangesError> {
        (*check)
            .without(Extent::elements(self.address.as_ptr().cast_const(), METADATA_HANDLE_BYTES))?
            .without(Extent::elements(self.handle().bytes, self.handle().bytes_len))?
            .without(Extent::elements(self.tables(), self.handle().table_bytes))
    }

    /// Separates `writable` from the handle, metadata bytes and tables without staging an array.
    // reason: one out-of-line check avoids per-extent call overhead and `[Extent; 3]` stack arrays
    // on Cortex-M33 (PR1/PR2/PR3).
    #[inline(never)]
    pub(crate) fn separate_retained(
        &self,
        writable: &[Extent],
        separated: Separated,
    ) -> Result<Separated, Status> {
        let separated = admission::check_one_borrowed(
            writable,
            Extent::elements(self.address.as_ptr().cast_const(), METADATA_HANDLE_BYTES),
            separated,
        )?;
        let separated = admission::check_one_borrowed(
            writable,
            Extent::elements(self.handle().bytes, self.handle().bytes_len),
            separated,
        )?;
        admission::check_one_borrowed(
            writable,
            Extent::elements(self.tables(), self.handle().table_bytes),
            separated,
        )
    }

    /// The ranges the handle retains, which no writable buffer of a call may overlap: the
    /// handle, the metadata bytes and the tables.
    pub(crate) fn retained(&self) -> [Extent; METADATA_RETAINED] {
        [
            Extent::elements(self.address.as_ptr().cast_const(), METADATA_HANDLE_BYTES),
            Extent::elements(self.handle().bytes, self.handle().bytes_len),
            Extent::elements(self.tables(), self.handle().table_bytes),
        ]
    }

    /// The integers init recorded of the metadata.
    pub(crate) const fn opened(&self) -> &Opened {
        &self.handle().opened
    }

    /// Rebuilds the metadata.
    ///
    /// # Safety
    ///
    /// The handle is one [`crate::metadata::open`] wrote, and the metadata bytes and the
    /// workspace stay as that call left them.
    pub(crate) unsafe fn metadata<'call>(&self) -> Result<open::Metadata<'call>, Status> {
        let source = Slice { ptr: self.handle().bytes, len: self.handle().bytes_len };
        // SAFETY: the caller guarantees the metadata bytes stay readable and unchanged.
        let bytes = unsafe { admission::input(source) }?;
        let tables = Slice { ptr: self.tables(), len: self.handle().table_bytes };
        // SAFETY: the caller guarantees the tables after the handle stay as `open` wrote them.
        let tables = unsafe { admission::input(tables) }?;
        let Ok(metadata) = open::Metadata::reopen(bytes, tables, &self.handle().opened) else {
            return Err(Status::InvalidArgument);
        };
        Ok(metadata)
    }

    /// Rebuilds a compact borrowed view of the metadata without copying its `Opened` header or
    /// re-parsing its magic/version header.
    ///
    /// # Safety
    ///
    /// The handle is one [`crate::metadata::open`] wrote, and the metadata bytes and the
    /// workspace stay as that call left them.
    pub(crate) unsafe fn view<'call>(&self) -> Result<open::MetadataView<'call, '_>, Status> {
        let source = Slice { ptr: self.handle().bytes, len: self.handle().bytes_len };
        // SAFETY: the caller guarantees the metadata bytes stay readable and unchanged.
        let bytes = unsafe { admission::input(source) }?;
        let tables = Slice { ptr: self.tables(), len: self.handle().table_bytes };
        // SAFETY: the caller guarantees the tables after the handle stay as `open` wrote them.
        let tables = unsafe { admission::input(tables) }?;
        open::MetadataView::try_from_opened(bytes, tables, &self.handle().opened)
            .map_err(|_unopened| Status::InvalidArgument)
    }

    /// The handle, in the workspace the caller lends.
    const fn handle(&self) -> &MetadataHandle {
        // SAFETY: `admit_metadata` found the handle aligned in the workspace, which the caller
        // lends for the call; every field takes every bit pattern, and no call writes it.
        unsafe { self.address.cast::<MetadataHandle>().as_ref() }
    }

    /// The first byte of the tables.
    const fn tables(&self) -> *const u8 {
        self.address.as_ptr().cast_const().wrapping_add(METADATA_HANDLE_BYTES)
    }
}

/// A proof transaction handle a call has admitted. The handle stays in the caller's workspace
/// and is read there.
#[derive(Debug)]
pub(crate) struct AdmittedProofTransaction {
    /// The handle's address.
    address: NonNull<u8>,
}

impl AdmittedProofTransaction {
    /// Reconstructs an admitted proof transaction from a non-null handle address already verified
    /// by the caller.
    ///
    /// # Safety
    ///
    /// `address` is non-null and addresses a verified [`ProofTransactionHandle`].
    pub(crate) const unsafe fn from_verified(address: *const u8) -> Self {
        // SAFETY: the caller guarantees `address` is non-null and addresses a verified handle.
        Self { address: unsafe { NonNull::new_unchecked(address.cast_mut()) } }
    }

    /// The proof the transaction borrows.
    pub(crate) const fn proof(&self) -> Slice {
        self.handle().proof
    }

    /// The call the transaction borrows.
    pub(crate) const fn call(&self) -> Slice {
        self.handle().call
    }

    /// The explicit extension values the transaction borrows.
    pub(crate) const fn extension(&self) -> Slice {
        self.handle().extension
    }

    /// The implicit extension values the transaction borrows.
    pub(crate) const fn implicit(&self) -> Slice {
        self.handle().implicit
    }

    /// The proof's verification record, as init wrote it.
    pub(crate) const fn verified(&self) -> &Verified {
        &self.handle().verified
    }

    /// The runtime version the proof commits to.
    pub(crate) const fn spec_version(&self) -> u32 {
        self.handle().verified.spec_version()
    }

    /// The SS58 address prefix the proof commits to.
    pub(crate) const fn base58_prefix(&self) -> u16 {
        self.handle().verified.base58_prefix()
    }

    /// The token decimals the proof commits to.
    pub(crate) const fn decimals(&self) -> u8 {
        self.handle().verified.decimals()
    }

    /// The extrinsic version the proof records.
    pub(crate) const fn extrinsic_version(&self) -> u8 {
        self.handle().verified.extrinsic_version()
    }

    /// The number of transaction extensions the proof records.
    pub(crate) const fn extension_count(&self) -> u32 {
        self.handle().verified.extension_count()
    }

    /// The address type, as init recorded it.
    pub(crate) const fn address_ty(&self) -> TypeId {
        self.handle().verified.address_ty()
    }

    /// The call type, as init recorded it.
    pub(crate) const fn call_ty(&self) -> TypeId {
        self.handle().verified.call_ty()
    }

    /// The signature type, as init recorded it.
    pub(crate) const fn signature_ty(&self) -> TypeId {
        self.handle().verified.signature_ty()
    }

    /// The metadata digest the proof rebuilds, as init recorded it.
    pub(crate) const fn digest(&self) -> &[u8; crate::metadata::open::DIGEST_BYTES] {
        self.handle().verified.digest()
    }

    /// Reads the runtime name the proof commits to.
    ///
    /// # Safety
    ///
    /// The proof stays as the init export left it.
    pub(crate) unsafe fn spec_name<'call>(&self) -> Result<&'call [u8], Status> {
        // SAFETY: the caller guarantees the proof stays readable and unchanged.
        let proof = unsafe { admission::input(self.handle().proof) }?;
        self.handle().verified.spec_name(proof).map_err(|_unrecorded| Status::InvalidArgument)
    }

    /// Reads the token symbol the proof commits to.
    ///
    /// # Safety
    ///
    /// The proof stays as the init export left it.
    pub(crate) unsafe fn token_symbol<'call>(&self) -> Result<&'call [u8], Status> {
        // SAFETY: the caller guarantees the proof stays readable and unchanged.
        let proof = unsafe { admission::input(self.handle().proof) }?;
        self.handle().verified.token_symbol(proof).map_err(|_unrecorded| Status::InvalidArgument)
    }

    /// Reads the proof workspace bytes after the handle and owner byte.
    ///
    /// # Safety
    ///
    /// The workspace stays as the init export left it.
    pub(crate) unsafe fn proof_workspace_bytes<'call>(&self) -> Result<&'call [u8], Status> {
        let parts = proof_workspace(
            self.address,
            self.handle().workspace_len,
            PROOF_TRANSACTION_HANDLE_BYTES,
        );
        // SAFETY: the caller guarantees the workspace after the owner byte stays as written.
        unsafe { admission::input(parts) }
    }

    /// Rebuilds the compact leaf resolver without reopening extrinsic metadata or chain facts.
    ///
    /// # Safety
    ///
    /// The proof and workspace stay as the init export left them.
    pub(crate) unsafe fn leaf_view<'call>(&self) -> Result<LeafView<'call>, Status> {
        // SAFETY: the caller guarantees the proof stays readable and unchanged.
        let proof = unsafe { admission::input(self.handle().proof) }?;
        let parts = proof_workspace(
            self.address,
            self.handle().workspace_len,
            PROOF_TRANSACTION_HANDLE_BYTES,
        );
        // SAFETY: the caller guarantees the workspace after the owner byte stays as written.
        let workspace = unsafe { admission::input(parts) }?;
        parts::leaf_view(proof, workspace, &self.handle().verified)
            .map_err(|_unrecorded| Status::InvalidArgument)
    }

    /// Reads the explicit or implicit value and type id of the extension at `index` directly from
    /// the verified buffers without staging a full [`TransactionExtension`].
    ///
    /// # Safety
    ///
    /// The proof, extension, implicit and workspace bytes stay as the init export left them.
    pub(crate) unsafe fn extension_value_at<'call>(
        &self,
        index: usize,
        part: parts::ExtensionPart,
    ) -> Result<Result<(TypeId, &'call [u8]), ProofError>, Status> {
        // SAFETY: the caller guarantees the proof stays readable and unchanged.
        let proof = unsafe { admission::input(self.handle().proof) }?;
        // SAFETY: as for the proof.
        let extension = unsafe { admission::input(self.handle().extension) }?;
        // SAFETY: as for the proof.
        let implicit = unsafe { admission::input(self.handle().implicit) }?;
        // SAFETY: the caller guarantees the workspace after the owner byte stays as written.
        let workspace = unsafe { self.proof_workspace_bytes() }?;
        Ok(parts::extension_value_at(
            proof,
            extension,
            implicit,
            workspace,
            &self.handle().verified,
            index,
            part,
        ))
    }

    /// Returns the handle's address, which a cursor over the transaction keeps.
    pub(crate) const fn address(&self) -> *const u8 {
        self.address.as_ptr().cast_const()
    }

    /// Returns the address of the owner byte after the handle, which a value cursor over the
    /// transaction keeps.
    pub(crate) const fn ownership(&self) -> *const u8 {
        self.address().wrapping_add(PROOF_TRANSACTION_HANDLE_BYTES)
    }

    /// Separates `writable` from the workspace and four borrowed proof transaction buffers
    /// without staging an `[Extent; 5]` array on the stack.
    // reason: one out-of-line check avoids `[Extent; 5]` stack arrays on Cortex-M33 (PR1/PR2).
    #[inline(never)]
    pub(crate) fn separate_retained(
        &self,
        writable: &[Extent],
        separated: Separated,
    ) -> Result<Separated, Status> {
        let handle = self.handle();
        let separated = admission::check_one_borrowed(
            writable,
            Extent::elements(self.address.as_ptr().cast_const(), handle.workspace_len),
            separated,
        )?;
        let separated = admission::check_one_borrowed(writable, handle.proof.extent(), separated)?;
        let separated = admission::check_one_borrowed(writable, handle.call.extent(), separated)?;
        let separated =
            admission::check_one_borrowed(writable, handle.extension.extent(), separated)?;
        admission::check_one_borrowed(writable, handle.implicit.extent(), separated)
    }

    /// Checks one validated writable extent against the workspace and four borrowed buffers.
    #[inline]
    pub(crate) fn check_single(&self, check: &SingleCheck) -> Result<SingleCheck, RangesError> {
        let handle = self.handle();
        (*check)
            .without(Extent::elements(self.address.as_ptr().cast_const(), handle.workspace_len))?
            .without(handle.proof.extent())?
            .without(handle.call.extent())?
            .without(handle.extension.extent())?
            .without(handle.implicit.extent())
    }

    /// Rebuilds the transaction.
    ///
    /// # Safety
    ///
    /// The handle is one [`crate::metadata::open`] wrote, and the bytes it borrows and its
    /// workspace stay as that call left them.
    pub(crate) unsafe fn transaction<'call>(&self) -> Result<Transaction<'call>, Status> {
        // SAFETY: the caller guarantees the proof stays readable and unchanged.
        let proof = unsafe { admission::input(self.handle().proof) }?;
        // SAFETY: as for the proof.
        let call = unsafe { admission::input(self.handle().call) }?;
        // SAFETY: as for the proof.
        let extension = unsafe { admission::input(self.handle().extension) }?;
        // SAFETY: as for the proof.
        let implicit = unsafe { admission::input(self.handle().implicit) }?;
        let parts = proof_workspace(
            self.address,
            self.handle().workspace_len,
            PROOF_TRANSACTION_HANDLE_BYTES,
        );
        // SAFETY: the caller guarantees the workspace after the owner byte stays as written.
        let workspace = unsafe { admission::input(parts) }?;
        let values = TransactionValues { proof, call, extension, implicit };
        let Ok(transaction) = Transaction::reopen(&values, workspace, &self.handle().verified)
        else {
            return Err(Status::InvalidArgument);
        };
        Ok(transaction)
    }

    /// The handle's workspace, which a terminal write may not overlap; the bytes the proof
    /// borrows are consumed with it.
    pub(crate) fn workspace(&self) -> Extent {
        Extent::elements(self.address.as_ptr().cast_const(), self.handle().workspace_len)
    }

    /// Requires a transaction no cursor holds; a retained one is an invalid argument.
    ///
    /// # Safety
    ///
    /// The handle's workspace stays readable.
    pub(crate) unsafe fn require_available(self) -> Result<Self, Status> {
        // SAFETY: admission found the owner byte inside the workspace, which stays readable.
        match owned(unsafe { owner(self.address, PROOF_TRANSACTION_HANDLE_BYTES) })? {
            Owner::Available => Ok(self),
            Owner::Retained => Err(Status::InvalidArgument),
        }
    }

    /// Marks an available transaction as held by a signing transaction; a transaction already held
    /// is an invalid argument.
    ///
    /// # Safety
    ///
    /// The handle's workspace is writable, and no reference to its owner byte is live.
    pub(crate) unsafe fn retain(self) -> Result<ProofTransactionRetention, Status> {
        // SAFETY: admission found the owner byte inside the workspace, which stays readable.
        match owned(unsafe { owner(self.address, PROOF_TRANSACTION_HANDLE_BYTES) })? {
            Owner::Available => {
                // SAFETY: the caller guarantees the byte is writable and unborrowed.
                unsafe { mark(self.address, PROOF_TRANSACTION_HANDLE_BYTES, RETAINED) };
                Ok(ProofTransactionRetention { bound: self })
            }
            Owner::Retained => Err(Status::InvalidArgument),
        }
    }

    /// The handle, in the workspace the caller lends.
    const fn handle(&self) -> &ProofTransactionHandle {
        // SAFETY: `admit_proof_transaction` found the handle aligned in the workspace, which the
        // caller lends for the call; every field takes every bit pattern, and no call writes it.
        unsafe { self.address.cast::<ProofTransactionHandle>().as_ref() }
    }
}

/// A proof transaction handle a call has admitted, which a signing transaction holds.
#[derive(Debug)]
pub(crate) struct ProofTransactionRetention {
    /// The handle.
    bound: AdmittedProofTransaction,
}

impl ProofTransactionRetention {
    /// Reconstructs a retained proof transaction from a non-null handle address already verified
    /// by the caller.
    ///
    /// # Safety
    ///
    /// `address` is non-null and addresses a retained [`ProofTransactionHandle`].
    pub(crate) const unsafe fn from_verified(address: *const u8) -> Self {
        // SAFETY: the caller guarantees `address` is non-null and addresses a retained handle.
        Self { bound: unsafe { AdmittedProofTransaction::from_verified(address) } }
    }

    /// Marks the transaction consumed.
    ///
    /// # Safety
    ///
    /// The handle's workspace is writable, and no reference to its owner byte is live.
    pub(crate) const unsafe fn consume(self) {
        // SAFETY: the caller guarantees the byte is writable and unborrowed.
        unsafe { mark(self.bound.address, PROOF_TRANSACTION_HANDLE_BYTES, CONSUMED) };
    }
}

/// A proof value handle a call has admitted. The handle stays in the caller's workspace and is
/// read there.
#[derive(Debug)]
pub(crate) struct AdmittedProofValueCursor {
    /// The handle's address.
    address: NonNull<u8>,
}

impl AdmittedProofValueCursor {
    /// Reconstructs an admitted proof value handle from a non-null address already verified by
    /// the caller.
    ///
    /// # Safety
    ///
    /// `address` is non-null and addresses a verified [`ProofValueHandle`].
    pub(crate) const unsafe fn from_verified(address: *const u8) -> Self {
        // SAFETY: the caller guarantees `address` is non-null and addresses a verified handle.
        Self { address: unsafe { NonNull::new_unchecked(address.cast_mut()) } }
    }

    /// Returns the handle's address, which a cursor over the value keeps.
    pub(crate) const fn address(&self) -> *const u8 {
        self.address.as_ptr().cast_const()
    }

    /// Separates `writable` from the workspace, envelope and encoded value without staging an
    /// `[Extent; 3]` array on the stack.
    // reason: one out-of-line check avoids `[Extent; 3]` stack arrays on Cortex-M33 (PR1/PR2).
    #[inline(never)]
    pub(crate) fn separate_retained(
        &self,
        writable: &[Extent],
        separated: Separated,
    ) -> Result<Separated, Status> {
        let handle = self.handle();
        let separated = admission::check_one_borrowed(
            writable,
            Extent::elements(self.address.as_ptr().cast_const(), handle.workspace_len),
            separated,
        )?;
        let separated =
            admission::check_one_borrowed(writable, handle.envelope.extent(), separated)?;
        admission::check_one_borrowed(writable, handle.encoded.extent(), separated)
    }

    /// Checks one validated writable extent against the workspace, envelope and encoded value.
    #[inline]
    pub(crate) fn check_single(&self, check: &SingleCheck) -> Result<SingleCheck, RangesError> {
        let handle = self.handle();
        (*check)
            .without(Extent::elements(self.address.as_ptr().cast_const(), handle.workspace_len))?
            .without(handle.envelope.extent())?
            .without(handle.encoded.extent())
    }

    /// The ranges the value retains, which no writable buffer of a call may overlap: its
    /// workspace, the envelope and the value's encoding.
    pub(crate) fn retained(&self) -> [Extent; PROOF_VALUE_RETAINED] {
        [
            Extent::elements(self.address.as_ptr().cast_const(), self.handle().workspace_len),
            self.handle().envelope.extent(),
            self.handle().encoded.extent(),
        ]
    }

    /// The envelope the handle borrows.
    pub(crate) const fn envelope(&self) -> Slice {
        self.handle().envelope
    }

    /// The value's encoding the handle borrows.
    pub(crate) const fn encoded(&self) -> Slice {
        self.handle().encoded
    }

    /// The value's type.
    pub(crate) const fn root_type_id(&self) -> TypeId {
        self.handle().root_type_id
    }

    /// The runtime version the proof commits to.
    pub(crate) const fn spec_version(&self) -> u32 {
        self.handle().verified.spec_version()
    }

    /// The SS58 address prefix the proof commits to.
    pub(crate) const fn base58_prefix(&self) -> u16 {
        self.handle().verified.base58_prefix()
    }

    /// The token decimals the proof commits to.
    pub(crate) const fn decimals(&self) -> u8 {
        self.handle().verified.decimals()
    }

    /// The metadata digest the proof rebuilds, as init recorded it.
    pub(crate) const fn digest(&self) -> &[u8; crate::metadata::open::DIGEST_BYTES] {
        self.handle().verified.digest()
    }

    /// Reads the runtime name the proof in the envelope commits to.
    ///
    /// # Safety
    ///
    /// The envelope stays as the init export left it.
    pub(crate) unsafe fn spec_name<'call>(&self) -> Result<&'call [u8], Status> {
        // SAFETY: the caller guarantees the envelope stays readable and unchanged.
        let proof = unsafe { self.proof_bytes() }?;
        self.handle().verified.spec_name(proof).map_err(|_unrecorded| Status::InvalidArgument)
    }

    /// Reads the token symbol the proof in the envelope commits to.
    ///
    /// # Safety
    ///
    /// The envelope stays as the init export left it.
    pub(crate) unsafe fn token_symbol<'call>(&self) -> Result<&'call [u8], Status> {
        // SAFETY: the caller guarantees the envelope stays readable and unchanged.
        let proof = unsafe { self.proof_bytes() }?;
        self.handle().verified.token_symbol(proof).map_err(|_unrecorded| Status::InvalidArgument)
    }

    /// Rebuilds the compact leaf resolver without reopening chain facts or extrinsic metadata.
    ///
    /// # Safety
    ///
    /// The envelope and workspace stay as the init export left them.
    pub(crate) unsafe fn leaf_view<'call>(&self) -> Result<LeafView<'call>, Status> {
        // SAFETY: the caller guarantees the envelope stays readable and unchanged.
        let proof = unsafe { self.proof_bytes() }?;
        let scratch =
            proof_workspace(self.address, self.handle().workspace_len, PROOF_VALUE_HANDLE_BYTES);
        // SAFETY: the caller guarantees the workspace after the owner byte stays as written.
        let scratch = unsafe { admission::input(scratch) }?;
        LeafView::reopen(proof, scratch, &self.handle().verified)
            .map_err(|_unrecorded| Status::InvalidArgument)
    }

    /// Requires a cursor to hold the value: a consumed value is reported, and an available one is
    /// an invalid argument.
    ///
    /// # Safety
    ///
    /// The handle's workspace stays readable.
    pub(crate) unsafe fn require_retained(self) -> Result<ProofValueRetention, Status> {
        // SAFETY: admission found the owner byte inside the workspace, which stays readable.
        match owned(unsafe { owner(self.address, PROOF_VALUE_HANDLE_BYTES) })? {
            Owner::Retained => Ok(ProofValueRetention { bound: self }),
            Owner::Available => Err(Status::InvalidArgument),
        }
    }

    /// Marks an available value as held by a cursor; a value a cursor already holds is an invalid
    /// argument.
    ///
    /// # Safety
    ///
    /// The handle's workspace is writable, and no reference to its owner byte is live.
    pub(crate) unsafe fn retain(self) -> Result<ProofValueRetention, Status> {
        // SAFETY: admission found the owner byte inside the workspace, which stays readable.
        match owned(unsafe { owner(self.address, PROOF_VALUE_HANDLE_BYTES) })? {
            Owner::Available => {
                // SAFETY: the caller guarantees the byte is writable and unborrowed.
                unsafe { mark(self.address, PROOF_VALUE_HANDLE_BYTES, RETAINED) };
                Ok(ProofValueRetention { bound: self })
            }
            Owner::Retained => Err(Status::InvalidArgument),
        }
    }

    /// The handle, in the workspace the caller lends.
    const fn handle(&self) -> &ProofValueHandle {
        // SAFETY: `admit_proof_value` found the handle aligned in the workspace, which the caller
        // lends for the call; every field takes every bit pattern, and no call writes it.
        unsafe { self.address.cast::<ProofValueHandle>().as_ref() }
    }

    /// Reads the proof slice from the envelope using the recorded `proof_offset`.
    ///
    /// # Safety
    ///
    /// The envelope stays as the init export left it.
    unsafe fn proof_bytes<'call>(&self) -> Result<&'call [u8], Status> {
        // SAFETY: the caller guarantees the envelope stays readable and unchanged.
        let envelope = unsafe { admission::input(self.handle().envelope) }?;
        let Ok(offset) = usize::try_from(self.handle().proof_offset) else {
            return Err(Status::InvalidArgument);
        };
        envelope.get(offset..).filter(|proof| !proof.is_empty()).ok_or(Status::InvalidArgument)
    }
}

/// A proof value handle a call has admitted, whose values a cursor holds.
#[derive(Debug)]
pub(crate) struct ProofValueRetention {
    /// The handle.
    bound: AdmittedProofValueCursor,
}

impl ProofValueRetention {
    /// Returns the admitted handle.
    pub(crate) const fn bound(&self) -> &AdmittedProofValueCursor {
        &self.bound
    }

    /// Marks the value consumed.
    ///
    /// # Safety
    ///
    /// The handle's workspace is writable, and no reference to its owner byte is live.
    pub(crate) const unsafe fn consume(self) {
        // SAFETY: the caller guarantees the byte is writable and unborrowed.
        unsafe { mark(self.bound.address, PROOF_VALUE_HANDLE_BYTES, CONSUMED) };
    }
}

/// An owner byte a call admits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owner {
    /// No cursor holds the proof's values.
    Available,
    /// A cursor holds the proof's values.
    Retained,
}

/// Admits a metadata handle: a null, misaligned or address-overflowing pointer, or a handle that
/// does not hold its own address and the address of the tables after it, is an invalid argument.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses [`METADATA_HANDLE_BYTES`] readable bytes.
pub(crate) unsafe fn admit_metadata(
    carrier: Option<NonNull<Metadata>>,
) -> Result<AdmittedMetadata, Status> {
    let address = located(carrier, METADATA_HANDLE_BYTES)?;
    // SAFETY: `located` checked the alignment and the extent; the caller guarantees the bytes
    // are readable, and every bit pattern is an address.
    let own = unsafe { address.cast::<*const u8>().read() };
    if own.addr() != address.addr().get() {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: as above; every field of the handle takes every bit pattern.
    let handle = unsafe { address.cast::<MetadataHandle>().as_ref() };
    if handle.tables.addr() != address.addr().get().wrapping_add(METADATA_HANDLE_BYTES) {
        return Err(Status::InvalidArgument);
    }
    let table_bytes = handle.table_bytes;
    if isize::try_from(table_bytes).is_err()
        || Range::try_new(handle.tables.addr(), table_bytes).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    Ok(AdmittedMetadata { address })
}

/// Admits a proof transaction handle: a handle that does not hold its own address, a workspace
/// past the handle and the address of the owner byte after the handle is an invalid argument, and
/// its owner must be available or retained.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_transaction_init` filled.
pub(crate) unsafe fn admit_proof_transaction(
    carrier: Option<NonNull<ProofTransaction>>,
) -> Result<AdmittedProofTransaction, Status> {
    let address = located(carrier, PROOF_TRANSACTION_HANDLE_BYTES)?;
    // SAFETY: `located` checked the alignment and the extent; the caller guarantees the bytes
    // are readable, and every field of the handle takes every bit pattern.
    let handle = unsafe { address.cast::<ProofTransactionHandle>().as_ref() };
    let workspace_len = handle.workspace_len;
    if isize::try_from(workspace_len).is_err()
        || Range::try_new(address.addr().get(), workspace_len).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    let ownership = address.addr().get().wrapping_add(PROOF_TRANSACTION_HANDLE_BYTES);
    if handle.address.addr() != address.addr().get()
        || workspace_len <= PROOF_TRANSACTION_HANDLE_BYTES
        || handle.ownership.addr() != ownership
    {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the workspace holds more bytes than the handle, so the owner byte is in it.
    let _: Owner = owned(unsafe { owner(address, PROOF_TRANSACTION_HANDLE_BYTES) })?;
    Ok(AdmittedProofTransaction { address })
}

/// Admits a proof transaction handle and requires its owner byte to be retained in one check,
/// avoiding a second owner-byte read in signing-transaction admission.
///
/// # Safety
///
/// As [`admit_proof_transaction`].
#[inline]
pub(crate) unsafe fn admit_retained_proof_transaction(
    carrier: Option<NonNull<ProofTransaction>>,
) -> Result<AdmittedProofTransaction, Status> {
    let address = located(carrier, PROOF_TRANSACTION_HANDLE_BYTES)?;
    // SAFETY: `located` checked the alignment and the extent; the caller guarantees the bytes
    // are readable, and every field of the handle takes every bit pattern.
    let handle = unsafe { address.cast::<ProofTransactionHandle>().as_ref() };
    let workspace_len = handle.workspace_len;
    if isize::try_from(workspace_len).is_err()
        || Range::try_new(address.addr().get(), workspace_len).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    let ownership = address.addr().get().wrapping_add(PROOF_TRANSACTION_HANDLE_BYTES);
    if handle.address.addr() != address.addr().get()
        || workspace_len <= PROOF_TRANSACTION_HANDLE_BYTES
        || handle.ownership.addr() != ownership
    {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the workspace holds more bytes than the handle, so the owner byte is in it.
    match owned(unsafe { owner(address, PROOF_TRANSACTION_HANDLE_BYTES) })? {
        Owner::Retained => Ok(AdmittedProofTransaction { address }),
        Owner::Available => Err(Status::InvalidArgument),
    }
}

/// Admits a proof value handle: a handle that does not hold its own address and the workspace
/// after it is an invalid argument, and its owner must be available or retained.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_value_init` filled.
pub(crate) unsafe fn admit_proof_value(
    carrier: Option<NonNull<ProofValueCursor>>,
) -> Result<AdmittedProofValueCursor, Status> {
    let address = located(carrier, PROOF_VALUE_HANDLE_BYTES)?;
    // SAFETY: `located` checked the alignment and the extent; the caller guarantees the bytes
    // are readable, and every field of the handle takes every bit pattern.
    let handle = unsafe { address.cast::<ProofValueHandle>().as_ref() };
    let workspace_len = handle.workspace_len;
    if isize::try_from(workspace_len).is_err()
        || Range::try_new(address.addr().get(), workspace_len).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    let ownership = address.addr().get().wrapping_add(PROOF_VALUE_HANDLE_BYTES);
    if handle.address.addr() != address.addr().get()
        || workspace_len <= PROOF_VALUE_HANDLE_BYTES
        || handle.ownership.addr() != ownership
    {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the workspace holds more bytes than the handle, so the owner byte is in it.
    let _: Owner = owned(unsafe { owner(address, PROOF_VALUE_HANDLE_BYTES) })?;
    Ok(AdmittedProofValueCursor { address })
}

/// The address of a handle pointer that is not null, is aligned and does not end past the last
/// address with `bytes` bytes.
fn located<T>(carrier: Option<NonNull<T>>, bytes: usize) -> Result<NonNull<u8>, Status> {
    let address = carrier.ok_or(Status::InvalidArgument)?.cast::<u8>();
    if !address.addr().get().is_multiple_of(WORKSPACE_ALIGNMENT)
        || Range::try_new(address.addr().get(), bytes).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    Ok(address)
}

/// Reads the owner byte after a handle of `handle_bytes` bytes at `address`.
///
/// # Safety
///
/// The byte is readable.
const unsafe fn owner(address: NonNull<u8>, handle_bytes: usize) -> u8 {
    let byte = address.as_ptr().cast_const().wrapping_add(handle_bytes);
    // SAFETY: the caller guarantees the byte after the handle is readable.
    unsafe { byte.read() }
}

/// Writes `state` to the owner byte after a handle of `handle_bytes` bytes at `address`.
///
/// # Safety
///
/// The byte is writable and no reference to it is live.
const unsafe fn mark(address: NonNull<u8>, handle_bytes: usize, state: u8) {
    let byte = address.as_ptr().wrapping_add(handle_bytes);
    // SAFETY: the caller guarantees the byte after the handle is writable and unborrowed.
    unsafe { byte.write(state) };
}

/// Admits an owner byte: available and retained proofs are admitted, a consumed one is reported,
/// and any other byte is an invalid argument.
const fn owned(owner: u8) -> Result<Owner, Status> {
    match owner {
        AVAILABLE => Ok(Owner::Available),
        RETAINED => Ok(Owner::Retained),
        CONSUMED => Err(Status::Consumed),
        _ => Err(Status::InvalidArgument),
    }
}

/// The bytes of a proof workspace after its handle and owner byte.
const fn proof_workspace(address: NonNull<u8>, workspace_len: usize, handle_bytes: usize) -> Slice {
    let start = handle_bytes.saturating_add(OWNER_BYTES);
    Slice {
        ptr: address.as_ptr().cast_const().wrapping_add(start),
        len: workspace_len.saturating_sub(start),
    }
}

/// The slice that lends `bytes` to a later call.
const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}
