//! The view exports: a transaction's mortality and signer.

use core::mem::offset_of;
use core::ptr::{self, NonNull};
use core::slice;

use crypto::{hash, ss58};
use subtensor::signing_transaction::MortalHeader;

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::range::{Extent, SingleCheck};
use crate::slice::Slice;
use crate::status::Status;
use crate::subtensor::signing_transaction::{
    self, AdmittedSigning, MortalView, MortalityView, SigningTransaction,
};

/// Bytes of the contiguous state root and extrinsics root pair.
const ROOTS_BYTES: usize = 2 * hash::BLAKE2_256_BYTES;

const _: () = assert!(
    offset_of!(MortalView, extrinsics_root)
        == offset_of!(MortalView, state_root) + hash::BLAKE2_256_BYTES,
    "state_root and extrinsics_root are contiguous in MortalView",
);

/// Writes a transaction's mortality.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_mortality_view`].
pub(crate) unsafe fn mortality(
    transaction: Option<NonNull<SigningTransaction>>,
    out_mortality: Option<NonNull<MortalityView>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a signing transaction the init export wrote.
    let (admitted_signing, _) = unsafe {
        signing_transaction::admit_signing(transaction, [Extent::pointee(out_mortality)], [])
    }?;
    let output = crate::slice::aligned(out_mortality).map_err(Status::pointer)?;
    let Some(record) = admitted_signing.mortal() else {
        // SAFETY: the out-parameter is admitted aligned, writable and separated; immortal is all
        // zeros (`MORTALITY_IMMORTAL == 0`).
        unsafe { output.write_bytes(0, 1) };
        return Ok(());
    };
    // SAFETY: `out` is admitted aligned, writable and separated, and the header stays readable.
    unsafe { write_mortal(output, &admitted_signing, &record) }
}

/// Validates the mortal header fields and writes [`MortalityView`] into `out` without staging a
/// full view on the stack.
///
/// # Safety
///
/// `out` is admitted aligned, writable and separated from the workspace and header, and the
/// header `admitted_signing` borrows stays readable and unchanged.
#[inline]
unsafe fn write_mortal(
    output: NonNull<MortalityView>,
    admitted_signing: &AdmittedSigning,
    record: &MortalHeader,
) -> Result<(), Status> {
    let lent = admitted_signing.handle().header();
    if isize::try_from(lent.len).is_err() {
        return Err(Status::InvalidArgument);
    }
    let header = if lent.len == 0 {
        &[]
    } else {
        // SAFETY: `separate_from_slices` verified `lent.ptr` is non-null and `ptr + len` does
        // not overflow; `len <= isize::MAX`, and the caller guarantees the header stays readable.
        unsafe { slice::from_raw_parts(lent.ptr, lent.len) }
    };
    let digest = record.digest(header).ok_or(Status::InvalidArgument)?;
    let parent_hash = MortalHeader::parent_hash(header).ok_or(Status::InvalidArgument)?;
    let roots_start =
        record.digest_offset.checked_sub(ROOTS_BYTES).ok_or(Status::InvalidArgument)?;
    let roots = header.get(roots_start..record.digest_offset).ok_or(Status::InvalidArgument)?;
    let view_ptr = output.as_ptr();
    // SAFETY: `view_ptr` is admitted aligned, writable and separated.
    let kind = unsafe { &raw mut (*view_ptr).kind };
    // SAFETY: as above.
    unsafe { kind.write(signing_transaction::MORTALITY_MORTAL) };
    // SAFETY: as above.
    let gap = unsafe { &raw mut (*view_ptr).gap };
    // SAFETY: as above.
    unsafe { gap.write([0; signing_transaction::VIEW_GAP]) };
    // SAFETY: as above.
    let mortal = unsafe { &raw mut (*view_ptr).mortal };
    // SAFETY: `mortal` is aligned, writable and separated from every source buffer.
    let header_out = unsafe { &raw mut (*mortal).encoded_header };
    // SAFETY: as above.
    unsafe { header_out.write(lent) };
    // SAFETY: as above.
    let digest_out = unsafe { &raw mut (*mortal).encoded_digest };
    // SAFETY: as above.
    unsafe { digest_out.write(Slice { ptr: digest.as_ptr(), len: digest.len() }) };
    // SAFETY: as above.
    let block_hash_out = unsafe { &raw mut (*mortal).block_hash }.cast::<u8>();
    // SAFETY: as above.
    unsafe {
        ptr::copy_nonoverlapping(
            admitted_signing.handle().block_hash.as_ptr(),
            block_hash_out,
            hash::BLAKE2_256_BYTES,
        );
    }
    // SAFETY: as above.
    let parent_hash_out = unsafe { &raw mut (*mortal).parent_hash }.cast::<u8>();
    // SAFETY: as above.
    unsafe {
        ptr::copy_nonoverlapping(parent_hash.as_ptr(), parent_hash_out, hash::BLAKE2_256_BYTES)
    };
    let roots_out = mortal.cast::<u8>().wrapping_add(offset_of!(MortalView, state_root));
    // SAFETY: `mortal` has full `MortalView` provenance, `state_root` and `extrinsics_root` are
    // contiguous, and `roots` spans `ROOTS_BYTES` inside `header`.
    unsafe { ptr::copy_nonoverlapping(roots.as_ptr(), roots_out, ROOTS_BYTES) };
    // SAFETY: as above.
    let number_out = unsafe { &raw mut (*mortal).number };
    // SAFETY: as above.
    unsafe { number_out.write(record.number) };
    // SAFETY: as above.
    let period_out = unsafe { &raw mut (*mortal).period };
    // SAFETY: as above.
    unsafe { period_out.write(record.period) };
    // SAFETY: as above.
    let death_out = unsafe { &raw mut (*mortal).death_exclusive };
    // SAFETY: as above.
    unsafe { death_out.write(record.number.saturating_add(record.period)) };
    Ok(())
}

/// Writes a transaction's signer.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_account`].
pub(crate) unsafe fn account_of(
    transaction: Option<NonNull<SigningTransaction>>,
    out_account: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let _ = SingleCheck::new(Extent::pointee(out_account)).map_err(Status::ranges)?;
    // SAFETY: the caller guarantees a signing transaction the init export wrote, when not null.
    let admitted_signing = unsafe { signing_transaction::locate(transaction.map(NonNull::cast)) }?;
    // SAFETY: the signing transaction is located and `out_account`'s extent is valid.
    unsafe { copy_account_admitted(&admitted_signing, out_account) }
}

/// Separates `out_account` from a located signing transaction and copies the 32-byte account out
/// of line so consumed-handle rejections stay within the 48-byte stack frame budget.
///
/// # Safety
///
/// `admitted_signing` is located and `out_account`, when not null, is writable.
// reason: stack-frame barrier keeping `separate_from_slices` and copy spills off
// consumed-handle rejections of `bittensor_metal_subtensor_signing_transaction_account`.
#[inline(never)]
unsafe fn copy_account_admitted(
    admitted_signing: &AdmittedSigning,
    out_account: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    // SAFETY: the signing transaction's workspace stays readable.
    let _ =
        unsafe { admitted_signing.separate_from_slices(&[Extent::pointee(out_account)], None) }?;
    let output = admission::admitted(out_account)?;
    let source = admitted_signing.account_bytes().as_ptr();
    // SAFETY: the out-parameter is admitted writable and separated from every buffer.
    unsafe {
        ptr::copy_nonoverlapping(source, output.as_ptr().cast::<u8>(), ss58::ACCOUNT_ID_BYTES)
    };
    Ok(())
}
