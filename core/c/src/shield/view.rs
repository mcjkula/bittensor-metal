//! The read exports of a Shield transaction: its signers, its outer call and header, its next
//! key, its outer extensions and the inner signing message.

use core::ptr::{self, NonNull};

use crypto::ss58;
use metadata::proof::parts;
use runtime::extrinsic::message::{self, TransactionMessageError};
use shield::transaction;
use subtensor::signing_transaction::MortalHeader;

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::H256;
use crate::metadata::proof_transaction::{self, ProofTransactionExtension};
use crate::metadata::query::MetadataCall;
use crate::range::{Extent, Range};
use crate::shield::ShieldTransaction;
use crate::shield::handle::{self, AdmittedShield};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// A hash of the outer header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OuterHash {
    /// The header's BLAKE2b-256.
    Block,
    /// The parent hash.
    Parent,
    /// The state root.
    State,
    /// The extrinsics root.
    Extrinsics,
}

/// A number of the outer header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OuterNumber {
    /// The block number.
    Number,
    /// The era's period.
    Period,
    /// The first block the outer transaction is no longer valid in.
    DeathExclusive,
}

/// Admits an out-parameter of a read.
type Admit<T> = fn(Option<NonNull<T>>) -> Result<NonNull<T>, Status>;

/// Admits `carrier` with the one out-parameter `out` of a read, and returns them; `admit`
/// admits the out-parameter, at any alignment or at its own.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote,
/// whose buffers stay.
unsafe fn admit_read<T>(
    carrier: Option<NonNull<ShieldTransaction>>,
    output: Option<NonNull<T>>,
    admit: Admit<T>,
) -> Result<(AdmittedShield, NonNull<T>), Status> {
    let pointer = admit(output)?;
    // SAFETY: the caller's guarantee passes on.
    let (shield, _) =
        unsafe { handle::admit_review(carrier.map(NonNull::cast), [Extent::pointee(output)], []) }?;
    Ok((shield, pointer))
}

/// Admits an aligned out-parameter holding pointer fields.
fn aligned<T>(output: Option<NonNull<T>>) -> Result<NonNull<T>, Status> {
    slice::aligned(output).map_err(Status::pointer)
}

/// Writes `value` to `out` once the transaction is admitted, `admit` admitting `out`.
///
/// # Safety
///
/// As [`admit_read`], and `out`, when not null, is valid for a write.
unsafe fn read<T, F: FnOnce(&AdmittedShield) -> T>(
    carrier: Option<NonNull<ShieldTransaction>>,
    output: Option<NonNull<T>>,
    admit: Admit<T>,
    value: F,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on.
    let (shield, pointer) = unsafe { admit_read(carrier, output, admit) }?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(pointer, value(&shield)) };
    Ok(())
}

/// Returns the outer signer account id of an admitted Shield transaction.
const fn outer_account_id(shield: &AdmittedShield) -> AccountId32 {
    AccountId32 { bytes: shield.account() }
}

/// Returns the static outer call metadata names for `MevShield::submit_encrypted`.
const fn outer_call_names(_shield: &AdmittedShield) -> MetadataCall {
    MetadataCall {
        pallet_name: Slice {
            ptr: transaction::MEV_SHIELD.as_ptr(),
            len: transaction::MEV_SHIELD.len(),
        },
        call_name: Slice {
            ptr: transaction::SUBMIT_ENCRYPTED.as_ptr(),
            len: transaction::SUBMIT_ENCRYPTED.len(),
        },
    }
}

/// Writes the inner signer to `output_account`.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote,
/// whose buffers stay; `output_account`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_inner_account(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_account: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { inner_account(carrier, output_account) })
}

/// [`bittensor_metal_shield_transaction_inner_account`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`].
unsafe fn inner_account(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_account: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let pointer = admission::admitted(output_account)?;
    // SAFETY: the caller guarantees a Shield transaction the init export wrote, when not null.
    let _ = unsafe { handle::locate_header(carrier.map(NonNull::cast)) }?;
    // SAFETY: the caller's guarantees pass on.
    unsafe { copy_inner_account(carrier, pointer) }
}

/// Admits a live Shield transaction and copies its inner signer into `pointer` out of line so
/// consumed-handle rejections stay within the 64-byte stack frame budget.
///
/// # Safety
///
/// `carrier` addresses a live Shield transaction and `pointer` is an admitted writable account.
// reason: stack-frame barrier keeping `AdmittedShield` and `admit_review_slices` off
// consumed-handle rejections of `bittensor_metal_shield_transaction_inner_account` on Cortex-M33.
#[inline(never)]
unsafe fn copy_inner_account(
    carrier: Option<NonNull<ShieldTransaction>>,
    pointer: NonNull<AccountId32>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on.
    let (shield, _) = unsafe {
        handle::admit_review(carrier.map(NonNull::cast), [Extent::pointee(Some(pointer))], [])
    }?;
    let signing = shield.signing();
    let source = signing.account_bytes().as_ptr();
    // SAFETY: `pointer` is admitted writable and separated from every buffer of the call.
    unsafe {
        ptr::copy_nonoverlapping(source, pointer.as_ptr().cast::<u8>(), ss58::ACCOUNT_ID_BYTES)
    };
    Ok(())
}

/// Writes the outer signer to `output_account`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_account(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_account: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        read(carrier, output_account, admission::admitted, outer_account_id)
    })
}

/// Writes the names of the outer call, `MevShield::submit_encrypted`, to `output_call`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_call(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_call: Option<NonNull<MetadataCall>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { read(carrier, output_call, aligned, outer_call_names) })
}

/// Writes the outer header the transaction borrows to `output_header`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_header`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_encoded_header(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_header: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        read(carrier, output_header, aligned, AdmittedShield::encoded_header)
    })
}

/// Writes the outer header's BLAKE2b-256 to `output_hash`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_hash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_block_hash(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_hash(carrier, output_hash, OuterHash::Block) })
}

/// Writes the outer header's parent hash to `output_hash`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_hash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_parent_hash(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_hash(carrier, output_hash, OuterHash::Parent) })
}

/// Writes the outer header's state root to `output_hash`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_hash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_state_root(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_hash(carrier, output_hash, OuterHash::State) })
}

/// Writes the outer header's extrinsics root to `output_hash`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_hash`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_extrinsics_root(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_hash(carrier, output_hash, OuterHash::Extrinsics) })
}

/// Writes the outer header's block number to `output_value`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_value`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_number(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_number(carrier, output_value, OuterNumber::Number) })
}

/// Writes the outer era's period to `output_value`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_value`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_period(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_number(carrier, output_value, OuterNumber::Period) })
}

/// Writes the first block the outer transaction is no longer valid in to `output_value`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_value`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_death_exclusive(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_number(carrier, output_value, OuterNumber::DeathExclusive) })
}

/// Writes the next key, inside the transaction's handle, to `output_key`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_key`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_next_key(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_key: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { read(carrier, output_key, aligned, AdmittedShield::next_key) })
}

/// Writes the block the next key expires at to `output_value`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_value`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_next_key_expires_at(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        read(carrier, output_value, admission::admitted, AdmittedShield::next_key_expires_at)
    })
}

/// Writes the number of outer extensions to `output_count`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_count`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_extension_count(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_count: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_extension_count(carrier, output_count) })
}

/// [`bittensor_metal_shield_transaction_outer_extension_count`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_outer_extension_count`].
unsafe fn outer_extension_count(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_count: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on.
    let (shield, pointer) = unsafe { admit_read(carrier, output_count, admission::admitted) }?;
    let count = shield.outer_extension_count()?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(pointer, count) };
    Ok(())
}

/// Writes the outer extension at `index` to `output_extension`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_extension`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_extension(
    carrier: Option<NonNull<ShieldTransaction>>,
    index: usize,
    output_extension: Option<NonNull<ProofTransactionExtension>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_extension(carrier, index, output_extension) })
}

/// [`bittensor_metal_shield_transaction_outer_extension`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_outer_extension`].
unsafe fn outer_extension(
    carrier: Option<NonNull<ShieldTransaction>>,
    index: usize,
    output_extension: Option<NonNull<ProofTransactionExtension>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on.
    let (shield, pointer) = unsafe { admit_read(carrier, output_extension, aligned) }?;
    // SAFETY: the signing transaction, its proof transaction and the outer values stay as
    // init left them; `pointer` is admitted and separated.
    unsafe { write_outer_extension(&shield, index, pointer) }
}

/// Reads the outer extension at `index` and publishes it to `pointer` out of line.
///
/// # Safety
///
/// The transaction's buffers stay readable and `pointer` is admitted, aligned and separated.
// reason: stack-frame barrier keeping TransactionExtension out of
// bittensor_metal_shield_transaction_outer_extension during admit_review_one on Cortex-M33.
#[inline(never)]
unsafe fn write_outer_extension(
    shield: &AdmittedShield,
    index: usize,
    pointer: NonNull<ProofTransactionExtension>,
) -> Result<(), Status> {
    let signing = shield.signing();
    let count =
        usize::try_from(signing.extension_count()).map_err(|_widened| Status::InvalidArgument)?;
    // SAFETY: the caller's guarantee passes on.
    let bounds = unsafe { shield.outer_bounds(count) }?;
    // SAFETY: the caller guarantees the proof stays readable.
    let proof = unsafe { signing.proof().bytes() }.map_err(Status::extent)?;
    // SAFETY: the caller guarantees the outer values stay readable.
    let extension = unsafe { shield.extension().bytes() }.map_err(Status::extent)?;
    // SAFETY: as above.
    let implicit = unsafe { shield.implicit().bytes() }.map_err(Status::extent)?;
    let found =
        parts::extension_at_recorded(proof, extension, implicit, bounds, signing.verified(), index)
            .map_err(|_unread| Status::InvalidArgument)?;
    // SAFETY: `pointer` is admitted aligned, writable and separated.
    unsafe { proof_transaction::write_extension(pointer, &found) };
    Ok(())
}

/// Writes the inner transaction's signing message to `output`, and its length to `output_written`,
/// or the length it needs when `output` is too short.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`]; `output`, when its pointer is not null,
/// is writable for its length, and `output_written`, when not null, valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_inner_signing_message_encode(
    carrier: Option<NonNull<ShieldTransaction>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { inner_signing_message_encode(carrier, output, output_written) })
}

/// [`bittensor_metal_shield_transaction_inner_signing_message_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_signing_message_encode`].
unsafe fn inner_signing_message_encode(
    carrier: Option<NonNull<ShieldTransaction>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let _: Option<Range> = output.extent().range().map_err(Status::extent)?;
    let written = admission::admitted(output_written)?;
    let writable = [output.extent(), Extent::pointee(output_written)];
    // SAFETY: the caller guarantees a Shield transaction the init export wrote.
    let (shield, _) = unsafe { handle::admit_review(carrier.map(NonNull::cast), writable, []) }?;
    // SAFETY: the signing transaction and its proof transaction stay as init left them.
    let payload = unsafe { shield.signing().payload() }?;
    match message::write_transaction_with(&payload, output.len, |offset, bytes| {
        // SAFETY: `output` is validated and separated from every buffer of the call;
        // `write_transaction_with` only invokes this callback with non-empty `bytes` fitting inside
        // `output.len`.
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), output.ptr.wrapping_add(offset), bytes.len());
        }
    }) {
        Ok(len) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written, len) };
            Ok(())
        }
        Err(TransactionMessageError::OutputTooSmall { required }) => {
            // SAFETY: as above.
            unsafe { admission::put(written, required) };
            Err(Status::OutputTooSmall)
        }
        Err(TransactionMessageError::TooLarge) => Err(Status::InvalidArgument),
    }
}

/// Writes a hash of the outer header to `output_hash`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_hash`.
unsafe fn outer_hash(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_hash: Option<NonNull<H256>>,
    which: OuterHash,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on.
    let (shield, pointer) = unsafe { admit_read(carrier, output_hash, admission::admitted) }?;
    let bytes = match which {
        OuterHash::Block => shield.block_hash(),
        OuterHash::Parent => {
            // SAFETY: the caller guarantees the header stays readable.
            let encoded = unsafe { shield.encoded_header().bytes() }.map_err(Status::extent)?;
            MortalHeader::parent_hash(encoded).ok_or(Status::InvalidArgument)?
        }
        OuterHash::State => {
            // SAFETY: the caller guarantees the header stays readable.
            let encoded = unsafe { shield.encoded_header().bytes() }.map_err(Status::extent)?;
            MortalHeader::state_root_ref(shield.digest_offset(), encoded)
                .ok_or(Status::InvalidArgument)?
        }
        OuterHash::Extrinsics => {
            // SAFETY: the caller guarantees the header stays readable.
            let encoded = unsafe { shield.encoded_header().bytes() }.map_err(Status::extent)?;
            MortalHeader::extrinsics_root_ref(shield.digest_offset(), encoded)
                .ok_or(Status::InvalidArgument)?
        }
    };
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(pointer, H256 { bytes: *bytes }) };
    Ok(())
}

/// Writes a number of the outer header to `output_value`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_inner_account`], for `output_value`.
unsafe fn outer_number(
    carrier: Option<NonNull<ShieldTransaction>>,
    output_value: Option<NonNull<u64>>,
    which: OuterNumber,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe {
        read(carrier, output_value, admission::admitted, |shield| match which {
            OuterNumber::Number => shield.number(),
            OuterNumber::Period => shield.period(),
            OuterNumber::DeathExclusive => shield.number().saturating_add(shield.period()),
        })
    }
}
