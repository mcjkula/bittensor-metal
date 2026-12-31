//! The handle at the start of a Shield transaction's workspace, its admission, and the outer
//! proof parts each call rebuilds from it.

use core::mem::offset_of;
use core::ptr::{self, NonNull};
use core::slice;

use bittensor_crypto::{hash, ss58};
use bittensor_metadata::proof::parts;
use bittensor_runtime::message::Payload;
use bittensor_shield::kem;
use bittensor_shield::transaction::{BindError, CallEncoding, NonceError};
use bittensor_subtensor::authorization::pq_descriptor;
use bittensor_subtensor::signing_transaction::{HeaderError, MortalHeader, MortalityError};

use crate::admission;
use crate::range::{Extent, Range, Separated, SingleCheck};
use crate::shield::bounds;
use crate::slice::Slice;
use crate::status::Status;
use crate::subtensor::signing_transaction::{self, AdmittedSigning, status};

/// The offset of the outer extension bounds after the handle, aligned to workspace alignment.
pub(crate) const TRANSACTION_END: usize = size_of::<ShieldHandle>();

/// A transaction no seal has been written for.
pub(crate) const INITIAL: u8 = 0;

/// A transaction whose outer call holds the sealed inner extrinsic.
pub(crate) const ENCRYPTED: u8 = 1;

/// A transaction whose outer extrinsic has been written.
pub(crate) const CONSUMED: u8 = 2;

/// Bytes reserved after `staging` for verified inner ML-DSA-65 authority (`generation: u64` LE,
/// 64-byte `current_commitment`, 64-byte `next_commitment`) used for same-account successor
/// validation at outer finalization.
pub(crate) const INNER_AUTHORITY_BYTES: usize =
    size_of::<u64>() + 2 * pq_descriptor::COMMITMENT_BYTES;

/// Returns the inner-authority reservation bytes needed after extension staging for `inner_mode`.
pub(crate) fn inner_authority_bytes(inner_mode: u8) -> usize {
    if bounds::is_mldsa65_stored_mode(inner_mode) { INNER_AUTHORITY_BYTES } else { 0 }
}

/// Bytes of the handle's fields up to the next key.
const KEY_FIELDS: usize = 15 * size_of::<usize>()
    + 3 * size_of::<u64>()
    + hash::BLAKE2_256_BYTES
    + ss58::ACCOUNT_ID_BYTES;

/// Bytes of the handle's fields.
const HANDLE_FIELDS: usize = KEY_FIELDS + kem::ENCAPSULATION_KEY_BYTES + 4;

/// Bytes of the handle after its fields, up to the alignment of a `u64`.
const HANDLE_TAIL: usize = match HANDLE_FIELDS.checked_next_multiple_of(align_of::<u64>()) {
    Some(end) => end - HANDLE_FIELDS,
    None => panic!("the handle's fields fit a usize"),
};

/// The handle at the start of a Shield transaction workspace, with the outer proof parts kept as
/// the bounds that follow it.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct ShieldHandle {
    /// The outer header's block number.
    number: u64,
    /// The outer era's period.
    period: u64,
    /// The block the next key expires at.
    next_key_expires_at: u64,
    /// The handle's own address, which a moved or forged handle does not hold.
    address: *const u8,
    /// Bytes of the workspace the transaction took, the handle included.
    workspace_len: usize,
    /// The signing transaction handle.
    signing: *const u8,
    /// The outer extension values.
    extension: *const u8,
    /// Bytes of the outer extension values.
    extension_len: usize,
    /// The outer implicit values.
    implicit: *const u8,
    /// Bytes of the outer implicit values.
    implicit_len: usize,
    /// The outer header.
    encoded_header: *const u8,
    /// Bytes of the outer header.
    encoded_header_len: usize,
    /// The offset of the outer header's digest.
    digest_offset: usize,
    /// Offset of the outer call, inner extrinsic and extension staging bytes.
    temporary_offset: usize,
    /// Bytes of the outer call buffer.
    outer_call_max: usize,
    /// Bytes of the inner extrinsic buffer.
    inner_extrinsic_max: usize,
    /// Bytes of the extension staging, the outer extension values' length.
    staging_len: usize,
    /// Bytes of the outer call once encrypted.
    outer_call_len: usize,
    /// The outer header's BLAKE2b-256.
    block_hash: [u8; hash::BLAKE2_256_BYTES],
    /// The outer signer.
    account: [u8; ss58::ACCOUNT_ID_BYTES],
    /// The next key.
    next_key: [u8; kem::ENCAPSULATION_KEY_BYTES],
    /// The indexes of `MevShield::submit_encrypted`.
    call: [u8; 2],
    /// [`INITIAL`], [`ENCRYPTED`] or [`CONSUMED`].
    state: u8,
    /// Packed inner (low nibble) and outer (high nibble) `BT_SHIELD_AUTHORIZATION_*` modes (or
    /// [`bounds::MODE_CLASSICAL_ANY`]).
    modes: u8,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; HANDLE_TAIL],
}

const _: () = assert!(
    size_of::<ShieldHandle>() == HANDLE_FIELDS + HANDLE_TAIL
        && offset_of!(ShieldHandle, next_key) == KEY_FIELDS
        && TRANSACTION_END.is_multiple_of(crate::shield::SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT)
        && align_of::<ShieldHandle>() <= crate::shield::SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT,
    "a Shield transaction handle fits TRANSACTION_END with no padding",
);

/// The section sizes of a Shield transaction's workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Layout {
    /// Bytes of the outer extension bounds.
    pub parts: usize,
    /// Offset of the temporary bytes.
    pub temporary_offset: usize,
    /// Bytes of the state proof's index.
    pub proof_index: usize,
    /// Bytes of the outer call buffer.
    pub outer_call: usize,
    /// Bytes of the inner extrinsic buffer.
    pub inner_extrinsic: usize,
    /// Bytes of the extension staging.
    pub extension_staging: usize,
    /// Bytes of the workspace.
    pub workspace: usize,
    /// The longest outer signed extrinsic.
    pub final_extrinsic_max: usize,
}

/// What init records of a bound Shield transaction.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Record<'call> {
    /// The workspace's sizes.
    pub layout: Layout,
    /// The signing transaction's address.
    pub signing: NonNull<u8>,
    /// The outer extension values.
    pub extension: &'call [u8],
    /// The outer implicit values.
    pub implicit: &'call [u8],
    /// The outer header.
    pub encoded_header: &'call [u8],
    /// The outer header's record.
    pub header: MortalHeader,
    /// The outer signer.
    pub account: [u8; ss58::ACCOUNT_ID_BYTES],
    /// The next key.
    pub next_key: &'call [u8; kem::ENCAPSULATION_KEY_BYTES],
    /// The block the next key expires at.
    pub next_key_expires_at: u32,
    /// The indexes of the outer call.
    pub call: CallEncoding,
    /// Bound inner mode byte (`BT_SHIELD_AUTHORIZATION_*` or [`bounds::MODE_CLASSICAL_ANY`]).
    pub inner_mode: u8,
    /// Bound outer mode byte (`BT_SHIELD_AUTHORIZATION_*` or [`bounds::MODE_CLASSICAL_ANY`]).
    pub outer_mode: u8,
}

/// A Shield transaction a call has admitted, with the signing transaction it holds. The handle
/// stays in the caller's workspace and is read there.
#[derive(Debug)]
pub(crate) struct AdmittedShield {
    /// The handle's address.
    address: NonNull<u8>,
}

impl ShieldHandle {
    /// Writes the handle for `record` directly into `address` without staging the 1,488-byte
    /// handle on the stack.
    ///
    /// # Safety
    ///
    /// `address` is aligned and writable for `size_of::<Self>()` bytes and does not overlap
    /// `record.next_key`.
    pub(crate) unsafe fn write_at(address: *mut u8, record: &Record<'_>) {
        let _: usize = record.signing.as_ptr().expose_provenance();
        // SAFETY: the caller guarantees `address` is writable for `size_of::<Self>()` bytes.
        unsafe { address.write_bytes(0, size_of::<Self>()) };
        // SAFETY: `address` is writable for `Self`.
        unsafe { Self::write_header_fields(address, record) };
        // SAFETY: `address` is writable for `Self` and does not overlap `record.next_key`.
        unsafe { Self::write_layout_and_key_fields(address, record) };
    }

    /// Writes the header, signing and borrowed-slice fields of `record` into `address`.
    ///
    /// # Safety
    ///
    /// `address` is aligned and writable for `size_of::<Self>()` bytes.
    #[inline]
    unsafe fn write_header_fields(address: *mut u8, record: &Record<'_>) {
        // SAFETY: each field offset lies inside `Self`.
        unsafe { write_shield_field(address, offset_of!(Self, number), record.header.number) };
        // SAFETY: as above.
        unsafe { write_shield_field(address, offset_of!(Self, period), record.header.period) };
        // SAFETY: as above.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, next_key_expires_at),
                u64::from(record.next_key_expires_at),
            );
        }
        // SAFETY: as above.
        unsafe { write_shield_field(address, offset_of!(Self, address), address.cast_const()) };
        // SAFETY: as above.
        unsafe {
            write_shield_field(address, offset_of!(Self, workspace_len), record.layout.workspace);
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, signing),
                record.signing.as_ptr().cast_const(),
            );
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(address, offset_of!(Self, extension), record.extension.as_ptr());
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(address, offset_of!(Self, extension_len), record.extension.len());
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(address, offset_of!(Self, implicit), record.implicit.as_ptr());
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(address, offset_of!(Self, implicit_len), record.implicit.len());
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, encoded_header),
                record.encoded_header.as_ptr(),
            );
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, encoded_header_len),
                record.encoded_header.len(),
            );
        }
    }

    /// Writes the layout offsets, block hash, account, next key and initial state into `address`.
    ///
    /// # Safety
    ///
    /// `address` is aligned and writable for `size_of::<Self>()` bytes and does not overlap
    /// `record.next_key`.
    #[inline]
    unsafe fn write_layout_and_key_fields(address: *mut u8, record: &Record<'_>) {
        // SAFETY: each field offset lies inside `Self`.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, digest_offset),
                record.header.digest_offset,
            );
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, temporary_offset),
                record.layout.temporary_offset,
            );
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(address, offset_of!(Self, outer_call_max), record.layout.outer_call);
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, inner_extrinsic_max),
                record.layout.inner_extrinsic,
            );
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(
                address,
                offset_of!(Self, staging_len),
                record.layout.extension_staging,
            );
        }
        // SAFETY: as above.
        unsafe {
            write_shield_field(address, offset_of!(Self, block_hash), record.header.block_hash);
        }
        // SAFETY: as above.
        unsafe { write_shield_field(address, offset_of!(Self, account), record.account) };
        let key_dst = address.wrapping_add(offset_of!(Self, next_key));
        // SAFETY: `key_dst` is writable for `ENCAPSULATION_KEY_BYTES` and does not overlap
        // `record.next_key`.
        unsafe {
            ptr::copy_nonoverlapping(
                record.next_key.as_ptr(),
                key_dst,
                kem::ENCAPSULATION_KEY_BYTES,
            );
        }
        let call = [record.call.pallet_index, record.call.call_index];
        // SAFETY: as above.
        unsafe { write_shield_field(address, offset_of!(Self, call), call) };
        // SAFETY: as above.
        unsafe { write_shield_field(address, offset_of!(Self, state), INITIAL) };
        let packed = bounds::pack_modes(record.inner_mode, record.outer_mode);
        // SAFETY: as above.
        unsafe { write_shield_field(address, offset_of!(Self, modes), packed) };
    }

    /// Whether the handle's buffers fit its workspace and its state is one init writes.
    fn fits(&self) -> bool {
        let values = Range::try_new(self.extension.addr(), self.extension_len).is_ok()
            && Range::try_new(self.implicit.addr(), self.implicit_len).is_ok();
        let header = Range::try_new(self.encoded_header.addr(), self.encoded_header_len).is_ok()
            && self.digest_offset <= self.encoded_header_len;
        let borrowed = values && header;
        let inner_mode = self.modes & 0x0F_u8;
        let outer_mode = self.modes >> 4_u8;
        let post_outer = self
            .staging_len
            .checked_add(inner_authority_bytes(inner_mode))
            .map(|tail| self.inner_extrinsic_max.max(tail));
        let transition_end = post_outer
            .and_then(|bytes| bytes.checked_add(self.outer_call_max))
            .and_then(|bytes| bytes.checked_add(self.temporary_offset));
        let buffers = self.temporary_offset >= TRANSACTION_END
            && transition_end.is_some_and(|end| end <= self.workspace_len)
            && self.outer_call_len <= self.outer_call_max;
        let modes_ok = self.state <= CONSUMED
            && bounds::is_valid_stored_mode(inner_mode)
            && bounds::is_valid_stored_mode(outer_mode);
        borrowed && buffers && modes_ok
    }
}

/// Writes `value` at `offset` bytes from `base` inside an admitted [`ShieldHandle`].
///
/// # Safety
///
/// `base.wrapping_add(offset)` is writable for `size_of::<T>()` bytes.
unsafe fn write_shield_field<T>(base: *mut u8, offset: usize, value: T) {
    // SAFETY: the caller guarantees `base + offset` is writable for `T`.
    unsafe { base.wrapping_add(offset).cast::<T>().write_unaligned(value) };
}

impl AdmittedShield {
    /// Returns the handle's address.
    pub(crate) const fn address(&self) -> NonNull<u8> {
        self.address
    }

    /// Returns the signing transaction.
    pub(crate) fn signing(&self) -> AdmittedSigning {
        let address = ptr::with_exposed_provenance::<u8>(self.handle().signing.addr());
        // SAFETY: `locate` verified `handle.signing` addresses a held signing transaction.
        unsafe { AdmittedSigning::from_verified(address) }
    }

    /// The workspace, which no writable buffer of a call may overlap.
    pub(crate) fn workspace(&self) -> Extent {
        Extent::elements(self.address.as_ptr().cast_const(), self.handle().workspace_len)
    }

    /// The outer header the handle borrows.
    pub(crate) const fn encoded_header(&self) -> Slice {
        Slice { ptr: self.handle().encoded_header, len: self.handle().encoded_header_len }
    }

    /// The outer extension values the handle borrows.
    pub(crate) const fn extension(&self) -> Slice {
        Slice { ptr: self.handle().extension, len: self.handle().extension_len }
    }

    /// The outer implicit values the handle borrows.
    pub(crate) const fn implicit(&self) -> Slice {
        Slice { ptr: self.handle().implicit, len: self.handle().implicit_len }
    }

    /// The outer header's block hash.
    pub(crate) const fn block_hash(&self) -> &[u8; hash::BLAKE2_256_BYTES] {
        &self.handle().block_hash
    }

    /// The outer header's digest offset.
    pub(crate) const fn digest_offset(&self) -> usize {
        self.handle().digest_offset
    }

    /// The outer header's block number.
    pub(crate) const fn number(&self) -> u64 {
        self.handle().number
    }

    /// The outer era's period.
    pub(crate) const fn period(&self) -> u64 {
        self.handle().period
    }

    /// The outer signer.
    pub(crate) const fn account(&self) -> [u8; ss58::ACCOUNT_ID_BYTES] {
        self.handle().account
    }

    /// The next key, inside the handle the caller lends.
    pub(crate) const fn next_key(&self) -> Slice {
        let offset = offset_of!(ShieldHandle, next_key);
        Slice {
            ptr: self.address.as_ptr().cast_const().wrapping_add(offset),
            len: kem::ENCAPSULATION_KEY_BYTES,
        }
    }

    /// The next key, as the handle holds it.
    pub(crate) const fn next_key_bytes(&self) -> &[u8; kem::ENCAPSULATION_KEY_BYTES] {
        &self.handle().next_key
    }

    /// The block the next key expires at.
    pub(crate) const fn next_key_expires_at(&self) -> u64 {
        self.handle().next_key_expires_at
    }

    /// The indexes of the outer call.
    pub(crate) const fn call(&self) -> CallEncoding {
        let [pallet_index, call_index] = self.handle().call;
        CallEncoding { pallet_index, call_index }
    }

    /// Returns the state.
    pub(crate) const fn state(&self) -> u8 {
        self.handle().state
    }

    /// Returns the bound inner authorization mode byte.
    pub(crate) const fn inner_mode(&self) -> u8 {
        self.handle().modes & 0x0F
    }

    /// Returns the bound outer authorization mode byte.
    pub(crate) const fn outer_mode(&self) -> u8 {
        self.handle().modes >> 4
    }

    /// Reconstructs the authenticated outer [`MortalHeader`] stored at init.
    pub(crate) const fn outer_mortal_header(&self) -> MortalHeader {
        let handle = self.handle();
        MortalHeader {
            block_hash: handle.block_hash,
            number: handle.number,
            period: handle.period,
            digest_offset: handle.digest_offset,
        }
    }

    /// The outer transaction's unshortened payload: the sealed outer call and the outer
    /// extension and implicit values.
    ///
    /// # Safety
    ///
    /// The transaction's buffers and the outer values stay as init and encrypt left them.
    pub(crate) unsafe fn outer_payload<'call>(&self) -> Result<Payload<'call>, Status> {
        // SAFETY: the caller's guarantee passes on.
        let call = unsafe { self.outer_call() };
        // SAFETY: as above.
        let extension = unsafe { self.extension().bytes() }.map_err(Status::extent)?;
        // SAFETY: as above.
        let implicit = unsafe { self.implicit().bytes() }.map_err(Status::extent)?;
        Ok(Payload { call, extension, implicit })
    }

    /// Returns the number of outer extensions, matching the inner proof transaction.
    pub(crate) fn outer_extension_count(&self) -> Result<usize, Status> {
        usize::try_from(self.signing().extension_count())
            .map_err(|_widened| Status::InvalidArgument)
    }

    /// Returns the outer extension bounds recorded after the handle once `count` fits before
    /// the workspace's temporary bytes.
    ///
    /// # Safety
    ///
    /// The workspace stays as init left it.
    pub(crate) unsafe fn outer_bounds<'call>(
        &self,
        count: usize,
    ) -> Result<&'call [[u8; parts::EXTENSION_BOUNDS_BYTES]], Status> {
        let start = self.address.as_ptr().cast_const().wrapping_add(TRANSACTION_END);
        let bounds_end = count
            .checked_mul(parts::EXTENSION_BOUNDS_BYTES)
            .and_then(|bytes| bytes.checked_add(TRANSACTION_END));
        if bounds_end.is_none_or(|end| end > self.handle().temporary_offset) {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the bounds lie inside the workspace before its temporary bytes, which the
        // caller guarantees stay as init wrote them; every bit pattern is a bound.
        Ok(unsafe {
            slice::from_raw_parts(start.cast::<[u8; parts::EXTENSION_BOUNDS_BYTES]>(), count)
        })
    }

    /// The temporary bytes of the workspace: the outer call buffer, then the bytes the inner
    /// extrinsic and the extension staging share.
    ///
    /// # Safety
    ///
    /// The workspace is writable, and no other reference to its temporary bytes is live.
    pub(crate) unsafe fn buffers<'call>(&self) -> (&'call mut [u8], &'call mut [u8]) {
        let start = self.address.as_ptr().wrapping_add(self.handle().temporary_offset);
        let transition_len = self.handle().inner_extrinsic_max.max(self.handle().staging_len);
        let transition = start.wrapping_add(self.handle().outer_call_max);
        // SAFETY: `locate` found the outer call buffer and the transition bytes after it inside
        // the workspace; the caller guarantees they are writable and unborrowed.
        let outer_call = unsafe { slice::from_raw_parts_mut(start, self.handle().outer_call_max) };
        // SAFETY: as above.
        let transition = unsafe { slice::from_raw_parts_mut(transition, transition_len) };
        (outer_call, transition)
    }

    /// The extension staging bytes, after the outer call buffer.
    ///
    /// # Safety
    ///
    /// As [`Self::buffers`].
    pub(crate) const unsafe fn staging<'call>(&self) -> &'call mut [u8] {
        let offset = self.handle().temporary_offset.saturating_add(self.handle().outer_call_max);
        let start = self.address.as_ptr().wrapping_add(offset);
        // SAFETY: `locate` found the staging bytes inside the workspace after the outer call
        // buffer; the caller guarantees they are writable and unborrowed.
        unsafe { slice::from_raw_parts_mut(start, self.handle().staging_len) }
    }

    /// The stored inner ML-DSA-65 authority slot after extension staging, when `inner_mode` is
    /// ML-DSA-65.
    ///
    /// # Safety
    ///
    /// The workspace stays readable and no mutable reference to this slot is live.
    pub(crate) unsafe fn inner_authority<'call>(
        &self,
    ) -> Option<&'call [u8; INNER_AUTHORITY_BYTES]> {
        if !bounds::is_mldsa65_stored_mode(self.inner_mode()) {
            return None;
        }
        let offset = self
            .handle()
            .temporary_offset
            .saturating_add(self.handle().outer_call_max)
            .saturating_add(self.handle().staging_len);
        let start = self.address.as_ptr().cast_const().wrapping_add(offset);
        // SAFETY: `fits` verified `offset + INNER_AUTHORITY_BYTES <= workspace_len` whenever
        // `inner_mode` is ML-DSA-65; alignment of `[u8; INNER_AUTHORITY_BYTES]` is 1.
        Some(unsafe { &*start.cast::<[u8; INNER_AUTHORITY_BYTES]>() })
    }

    /// Mutable access to the stored inner ML-DSA-65 authority slot after extension staging, when
    /// `inner_mode` is ML-DSA-65.
    ///
    /// # Safety
    ///
    /// As [`Self::buffers`]; no reference to this slot or `buffers()` is live.
    pub(crate) unsafe fn inner_authority_mut<'call>(
        &self,
    ) -> Option<&'call mut [u8; INNER_AUTHORITY_BYTES]> {
        if !bounds::is_mldsa65_stored_mode(self.inner_mode()) {
            return None;
        }
        let offset = self
            .handle()
            .temporary_offset
            .saturating_add(self.handle().outer_call_max)
            .saturating_add(self.handle().staging_len);
        let start = self.address.as_ptr().wrapping_add(offset);
        // SAFETY: `fits` verified `offset + INNER_AUTHORITY_BYTES <= workspace_len` whenever
        // `inner_mode` is ML-DSA-65; alignment of `[u8; INNER_AUTHORITY_BYTES]` is 1.
        Some(unsafe { &mut *start.cast::<[u8; INNER_AUTHORITY_BYTES]>() })
    }

    /// Bytes of the written outer call.
    pub(crate) const fn outer_call_len(&self) -> usize {
        self.handle().outer_call_len
    }

    /// The written outer call.
    ///
    /// # Safety
    ///
    /// As [`Self::buffers`], read only.
    pub(crate) const unsafe fn outer_call<'call>(&self) -> &'call [u8] {
        let start = self.address.as_ptr().cast_const().wrapping_add(self.handle().temporary_offset);
        // SAFETY: `locate` found the outer call inside the workspace's outer call buffer; the
        // caller guarantees it stays as encrypt wrote it.
        unsafe { slice::from_raw_parts(start, self.handle().outer_call_len) }
    }

    /// The outer call buffer, writable, for wiping after final encoding.
    ///
    /// # Safety
    ///
    /// As [`Self::buffers`].
    pub(crate) const unsafe fn outer_call_mut<'call>(&self) -> &'call mut [u8] {
        let start = self.address.as_ptr().wrapping_add(self.handle().temporary_offset);
        // SAFETY: `locate` found the outer call buffer inside the workspace; the caller
        // guarantees it is writable and unborrowed.
        unsafe { slice::from_raw_parts_mut(start, self.handle().outer_call_max) }
    }

    /// Bytes of the inner extrinsic buffer.
    pub(crate) const fn inner_extrinsic_max(&self) -> usize {
        self.handle().inner_extrinsic_max
    }

    /// Records the encrypted outer call's length.
    ///
    /// # Safety
    ///
    /// The handle is writable, and no reference to its bytes is live.
    pub(crate) const unsafe fn encrypted(&mut self, outer_call_len: usize) {
        let handle = self.address.cast::<ShieldHandle>().as_ptr();
        // SAFETY: `locate` found the handle at its address, aligned; the caller guarantees it is
        // writable, and no reference to it is live.
        let length = unsafe { &raw mut (*handle).outer_call_len };
        // SAFETY: as above.
        let state = unsafe { &raw mut (*handle).state };
        // SAFETY: as above.
        unsafe { length.write(outer_call_len) };
        // SAFETY: as above.
        unsafe { state.write(ENCRYPTED) };
    }

    /// Records the transaction as consumed.
    ///
    /// # Safety
    ///
    /// As [`Self::encrypted`].
    pub(crate) const unsafe fn consumed(&mut self) {
        let handle = self.address.cast::<ShieldHandle>().as_ptr();
        // SAFETY: as in `encrypted`.
        let state = unsafe { &raw mut (*handle).state };
        // SAFETY: as above.
        unsafe { state.write(CONSUMED) };
    }

    /// Returns the signing transaction, to consume it.
    pub(crate) fn into_signing(self) -> AdmittedSigning {
        self.signing()
    }

    /// The handle, in the workspace the caller lends.
    const fn handle(&self) -> &ShieldHandle {
        // SAFETY: `locate` found the handle aligned in the workspace, which the caller lends
        // for the call; every field takes every bit pattern, and every write to the handle goes
        // through the address while no reference from here is live.
        unsafe { self.address.cast::<ShieldHandle>().as_ref() }
    }
}

/// Locates a live, non-consumed Shield handle without descending into the signing transaction.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote.
#[inline]
pub(crate) unsafe fn locate_header(
    carrier: Option<NonNull<u8>>,
) -> Result<NonNull<ShieldHandle>, Status> {
    let address = carrier.ok_or(Status::InvalidArgument)?;
    if !address.addr().get().is_multiple_of(crate::shield::SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT)
        || Range::try_new(address.addr().get(), size_of::<ShieldHandle>()).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the carrier is aligned and holds the handle's bytes; the caller guarantees they
    // are readable, and every field of the handle takes every bit pattern.
    let handle = unsafe { address.cast::<ShieldHandle>().as_ref() };
    let spans_workspace = handle.workspace_len >= TRANSACTION_END
        && isize::try_from(handle.workspace_len).is_ok()
        && Range::try_new(address.addr().get(), handle.workspace_len).is_ok();
    if handle.address.addr() != address.addr().get() || !spans_workspace || !handle.fits() {
        return Err(Status::InvalidArgument);
    }
    if handle.state == CONSUMED {
        return Err(Status::Consumed);
    }
    Ok(address.cast())
}

/// Admits a Shield transaction handle: a null or misaligned pointer, a handle that does not hold
/// its own address or whose buffers do not fit its workspace, and a signing transaction it does
/// not hold are invalid arguments; a consumed one is reported.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote.
pub(crate) unsafe fn locate(carrier: Option<NonNull<u8>>) -> Result<AdmittedShield, Status> {
    // SAFETY: the caller's guarantee passes on.
    let handle_ptr = unsafe { locate_header(carrier) }?;
    // SAFETY: `locate_header` verified the handle is aligned and readable.
    let handle = unsafe { handle_ptr.as_ref() };
    let signing_address = ptr::with_exposed_provenance::<u8>(handle.signing.addr());
    // SAFETY: the init export stored the address of a signing transaction its init export
    // wrote.
    let signing = unsafe { signing_transaction::locate(NonNull::new(signing_address.cast_mut())) }?;
    if signing.is_available() {
        return Err(Status::InvalidArgument);
    }
    Ok(AdmittedShield { address: handle_ptr.cast() })
}

/// Admits a Shield transaction with the writable and borrowed buffers of a call.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote,
/// whose buffers stay as it left them.
#[inline]
pub(crate) unsafe fn admit_review<const WRITABLE: usize, const BORROWED: usize>(
    carrier: Option<NonNull<u8>>,
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<(AdmittedShield, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    unsafe { admit_review_slices(carrier, &writable, &borrowed) }
}

/// Admits a Shield transaction with `writable` and `borrowed` slices.
///
/// # Safety
///
/// As [`admit_review`].
// reason: one slice implementation replaces three const-generic copies (1,128 bytes of
// Cortex-M33 PR1 link code).
#[inline(never)]
pub(crate) unsafe fn admit_review_slices(
    carrier: Option<NonNull<u8>>,
    writable: &[Extent],
    borrowed: &[Extent],
) -> Result<(AdmittedShield, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    let admitted = unsafe { locate(carrier) }?;
    // SAFETY: the signing transaction's workspace stays readable.
    let mut separated = unsafe { admitted.signing().separate_from_slices(writable, None) }?;
    if !borrowed.is_empty() {
        separated = admission::check_borrowed_slices(writable, borrowed, separated)?;
    }
    if let [only] = writable {
        let check = SingleCheck::new(*only).map_err(Status::ranges)?;
        let check = check
            .without(admitted.workspace())
            .and_then(|next| next.without(admitted.extension().extent()))
            .map_err(Status::ranges)?;
        separated = check
            .without(admitted.implicit().extent())
            .and_then(|next| next.without(admitted.encoded_header().extent()))
            .map(SingleCheck::finish)
            .map_err(Status::ranges)?;
    } else {
        separated = admission::check_one_borrowed(writable, admitted.workspace(), separated)?;
        separated =
            admission::check_one_borrowed(writable, admitted.extension().extent(), separated)?;
        separated =
            admission::check_one_borrowed(writable, admitted.implicit().extent(), separated)?;
        separated =
            admission::check_one_borrowed(writable, admitted.encoded_header().extent(), separated)?;
    }
    Ok((admitted, separated))
}

/// Admits a Shield transaction no seal has been written for.
///
/// # Safety
///
/// As [`admit_review`].
#[inline]
pub(crate) unsafe fn admit_initial<const WRITABLE: usize, const BORROWED: usize>(
    carrier: Option<NonNull<u8>>,
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<(AdmittedShield, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    let (admitted, separated) = unsafe { admit_review_slices(carrier, &writable, &borrowed) }?;
    if admitted.state() != INITIAL {
        return Err(Status::InvalidArgument);
    }
    Ok((admitted, separated))
}

/// Admits a Shield transaction whose outer call holds its seal.
///
/// # Safety
///
/// As [`admit_review`].
#[inline]
pub(crate) unsafe fn admit_encrypted<const WRITABLE: usize, const BORROWED: usize>(
    carrier: Option<NonNull<u8>>,
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<(AdmittedShield, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    let (admitted, separated) = unsafe { admit_review_slices(carrier, &writable, &borrowed) }?;
    if admitted.state() != ENCRYPTED {
        return Err(Status::InvalidArgument);
    }
    Ok((admitted, separated))
}

/// The status of a Shield transaction that is not bound.
pub(crate) const fn bind_status(failure: BindError) -> Status {
    match failure {
        BindError::InvalidCall(inner) | BindError::InvalidNonce(NonceError::InvalidType(inner)) => {
            status::schema(inner)
        }
        BindError::InvalidMortality(inner) => status::mortality(inner),
        BindError::InvalidHeader(inner) => status::header(inner),
        BindError::InvalidStorage(inner) => status::header(HeaderError::InvalidUpgrade(inner)),
        BindError::Malformed => Status::MetadataMalformed,
        BindError::InvalidKey => Status::ShieldInvalidKey,
        BindError::KeyExpired => Status::ShieldKeyExpired,
        BindError::ValidityMismatch => Status::ShieldValidityMismatch,
        BindError::InvalidGenesis(inner) => {
            status::mortality(MortalityError::InvalidGenesis(inner))
        }
        BindError::GenesisHashMismatch => Status::SubtensorGenesisHashMismatch,
        BindError::InvalidNonce(NonceError::InvalidProof(inner)) => status::proof(inner),
        BindError::InvalidNonce(NonceError::MetadataMismatch) | BindError::MetadataMismatch => {
            Status::RuntimeMetadataMismatch
        }
        BindError::NonceMismatch => Status::ShieldNonceMismatch,
    }
}
