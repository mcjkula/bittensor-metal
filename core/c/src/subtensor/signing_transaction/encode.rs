//! The encode exports: the signing message, and the signed extrinsic written in place once its
//! signature verifies.

use core::ptr::{self, NonNull};
use core::{ops, slice};

use crypto::ss58;
use runtime::extrinsic::message::{self, Payload, TransactionMessageError};
use runtime::extrinsic::sign::VerifyError;
use runtime::extrinsic::signed::in_place::{self, Placed};
use runtime::extrinsic::signed::{self, MultiSignature, Signer};
use subtensor::signing_transaction;

use crate::admission;
use crate::range::{self, Extent, Range, Separated, SingleCheck};
use crate::runtime::SchemeSignature;
use crate::slice::{MutSlice, Slice};
use crate::status::Status;
use crate::subtensor::signing_transaction::{AdmittedSigning, SigningTransaction, status};

/// Writes a transaction's signing message.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_signing_message_encode`].
pub(crate) unsafe fn signing_message(
    transaction: Option<NonNull<SigningTransaction>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let written = admission::admitted(out_written)?;
    let writable = [output.extent(), Extent::pointee(Some(written))];
    let validated = SingleCheck::new(writable[0])
        .and_then(|check| check.without(writable[1]))
        .map(SingleCheck::finish)
        .map_err(Status::ranges)?;
    // SAFETY: the caller guarantees a signing transaction the init export wrote.
    let admitted_signing =
        unsafe { crate::subtensor::signing_transaction::locate(transaction.map(NonNull::cast)) }?;
    // SAFETY: the signing transaction's workspace stays readable.
    let Separated { .. } =
        unsafe { admitted_signing.separate_from_slices(&writable, Some(validated)) }?;
    let bound = admitted_signing.proof_transaction();
    let call_slice = bound.call();
    let extension_slice = bound.extension();
    let implicit_slice = bound.implicit();
    if isize::try_from(output.len | call_slice.len | extension_slice.len | implicit_slice.len)
        .is_err()
    {
        return Err(Status::InvalidArgument);
    }
    let payload = Payload {
        // SAFETY: `separate_retained` verified non-null and non-overflowing range; length fits
        // `isize::MAX`, and the caller guarantees readable bytes.
        call: unsafe { validated_slice(call_slice) },
        // SAFETY: as above.
        extension: unsafe { validated_slice(extension_slice) },
        // SAFETY: as above.
        implicit: unsafe { validated_slice(implicit_slice) },
    };
    match message::write_transaction_with(&payload, output.len, |offset, bytes| {
        // SAFETY: `SingleCheck::new` and `separate_from_slices` validated and separated `output`;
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
        Err(TransactionMessageError::TooLarge) => Err(Status::RuntimeEncodeMismatch),
    }
}

/// Converts a `Slice` whose pointer, address range and `isize::MAX` bound were already validated.
///
/// # Safety
///
/// When `value.len != 0`, `value.ptr` is non-null, `value.ptr + value.len` does not overflow,
/// `value.len <= isize::MAX`, and the bytes stay readable and unchanged for `'call`.
#[inline]
unsafe fn validated_slice<'call>(value: Slice) -> &'call [u8] {
    if value.len == 0 {
        &[]
    } else {
        // SAFETY: the caller upholds all `slice::from_raw_parts` preconditions.
        unsafe { slice::from_raw_parts(value.ptr, value.len) }
    }
}

/// Verifies a signature and writes the signed extrinsic in place.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode`].
pub(crate) unsafe fn signed_extrinsic<T: SchemeSignature + Copy>(
    transaction: Option<NonNull<SigningTransaction>>,
    signature: Option<NonNull<T>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let lent_signature = Extent::pointee(Some(signature));
    const {
        assert!(align_of::<T>() == 1, "header signatures are byte arrays with alignment 1");
    }
    let _: Option<Range> = output.extent().range().map_err(Status::extent)?;
    let written = admission::admitted(out_written)?;
    // SAFETY: the caller guarantees a signing transaction the init export wrote.
    let (admitted_signing, _) = unsafe {
        crate::subtensor::signing_transaction::admit_signing(
            transaction,
            [Extent::pointee(Some(written))],
            [lent_signature],
        )
    }?;
    let bound = admitted_signing.proof_transaction();
    let separated = separate_signed(
        output.extent(),
        Extent::pointee(Some(written)),
        admitted_signing.workspace(),
        bound.workspace(),
        lent_signature,
    )?;
    if admitted_signing.handle().available != crate::subtensor::signing_transaction::AVAILABLE {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `signature` is admitted and separated from every writable buffer; `T` has alignment
    // 1 and every bit pattern is valid.
    let multi = unsafe { signature.as_ref() }.multi();
    let scheme = multi.scheme();
    let call_len = bound.call().len;
    let extension_len = bound.extension().len;
    let output_and_call_fit =
        isize::try_from(output.len).is_ok() && isize::try_from(call_len).is_ok();
    let extensions_fit =
        isize::try_from(extension_len).is_ok() && isize::try_from(bound.implicit().len).is_ok();
    if !output_and_call_fit || !extensions_fit {
        return Err(Status::InvalidArgument);
    }
    let required = signed::encoded_len(scheme, extension_len, call_len)
        .ok_or(Status::RuntimeEncodeMismatch)?;
    if output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the buffers are admitted, separated and validated for in-place construction.
    let len = unsafe {
        verify_and_write(&admitted_signing, multi, T::verify_multi, output, required, separated)
    }?;
    // SAFETY: the proof transaction's workspace is writable, as its init export required, and
    // no borrow of the transaction is used after this point.
    unsafe { admitted_signing.consume() };
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(written, len) };
    Ok(())
}

/// Separates `output`, `written`, both retained workspaces, and `signature` in its own frame so
/// temporary extent arrays drop before verification runs.
// reason: keeps 40 bytes of temporary `Extent` arrays off `signed_extrinsic`'s peak stack during
// `sr25519::verify` on Cortex-M33.
#[inline(never)]
fn separate_signed(
    output: Extent,
    written: Extent,
    signing_workspace: Extent,
    proof_workspace: Extent,
    signature: Extent,
) -> Result<Separated, Status> {
    let separated =
        admission::separate([output, written], [signing_workspace, proof_workspace, signature])?;
    range::check_disjoint_validated(signature, &[signing_workspace, proof_workspace])
        .map_err(Status::ranges)?;
    Ok(separated)
}

/// Signature verification callback shared across all three schemes.
type SignatureVerifier =
    fn(MultiSignature<'_>, &[u8; ss58::ACCOUNT_ID_BYTES], &[u8]) -> Result<bool, VerifyError>;

/// Verifies `multi` over `admitted_signing`'s payload and constructs the signed extrinsic in
/// `out`.
///
/// # Safety
///
/// `out` is writable and separated from the workspaces, signature and length destination; the
/// signing transaction's proof transaction and staging buffer stay readable/writable as init
/// left them.
// reason: stack-frame barrier keeping payload assembly, signature verification, and in-place
// construction out of early-rejection frames and collapsing 3 scheme copies into 1 symbol.
#[inline(never)]
unsafe fn verify_and_write(
    admitted_signing: &AdmittedSigning,
    multi: MultiSignature<'_>,
    verify: SignatureVerifier,
    output: MutSlice,
    required: usize,
    separated: Separated,
) -> Result<usize, Status> {
    // SAFETY: the proof transaction and its bytes stay as their init export left them.
    let payload = unsafe { admitted_signing.payload() }?;
    let account = &admitted_signing.handle().account;
    signing_transaction::verify_with(&payload, |message| verify(multi, account, message))
        .map_err(status::signing)?;
    let call = Slice { ptr: payload.call.as_ptr(), len: payload.call.len() };
    let extension = Slice { ptr: payload.extension.as_ptr(), len: payload.extension.len() };
    let target = MutSlice { ptr: output.ptr, len: required };
    // SAFETY: the call's bytes outside the written prefix are readable and no write of this call
    // reaches them.
    let call = unsafe { placed(call, target) };
    // SAFETY: as for the call.
    let extension = unsafe { placed(extension, target) };
    // SAFETY: the staging bytes end the workspace the init export wrote, which no other buffer
    // of the call overlaps.
    let staging = unsafe { admitted_signing.staging() };
    // SAFETY: the caller guarantees the output is writable; it is separated from the workspaces,
    // the signature and the length, and its overlap with the call and the extension values is
    // described by `placed`.
    let room =
        unsafe { in_place_room(output, required, &call.within, &extension.within, separated) }?;
    let encoding = admitted_signing.handle().encoding();
    let signer = Signer {
        address_tag: encoding.address,
        account_id: account,
        signature_tag: encoding.signature_tag(multi.scheme()),
        signature: multi,
    };
    in_place::write_constructed(&signer, &extension, &call, staging, room)
        .map_err(|failure| status::in_place(&failure))
}

/// Zero-initializes the bytes of `out` in `0..required` that do not lie inside `first` or
/// `second`, then returns the initialized `required`-byte prefix as an exclusive slice.
///
/// # Safety
///
/// `out` holds at least `required` writable bytes separated from every other writable buffer, as
/// evidenced by `separated`; bytes inside `first` and `second` are already initialized.
pub(crate) unsafe fn in_place_room<'call>(
    output: MutSlice,
    required: usize,
    first: &ops::Range<usize>,
    second: &ops::Range<usize>,
    separated: Separated,
) -> Result<&'call mut [u8], Status> {
    let Separated { .. } = separated;
    if output.len < required {
        return Err(Status::OutputTooSmall);
    }
    if required == 0 {
        return Ok(&mut []);
    }
    let first = first.start.min(required)..first.end.min(required);
    let second = second.start.min(required)..second.end.min(required);
    let (left, right) = if first.start <= second.start { (first, second) } else { (second, first) };
    let mut cursor: usize = 0;
    for keep in [left, right] {
        if keep.start >= keep.end {
            continue;
        }
        if cursor < keep.start {
            // SAFETY: `cursor < keep.start <= required <= out.len`.
            let destination = unsafe { output.ptr.add(cursor) };
            // SAFETY: `cursor..keep.start` lies inside `0..required <= out.len`, outside both
            // preserved ranges.
            unsafe { destination.write_bytes(0, keep.start.saturating_sub(cursor)) };
        }
        cursor = cursor.max(keep.end);
    }
    if cursor < required {
        // SAFETY: `cursor < required <= out.len`.
        let destination = unsafe { output.ptr.add(cursor) };
        // SAFETY: `cursor..required` lies inside `0..required <= out.len`, after both preserved
        // ranges.
        unsafe { destination.write_bytes(0, required.saturating_sub(cursor)) };
    }
    // SAFETY: all `required` bytes of `out` are now initialized and exclusively lent for `'call`.
    Ok(unsafe { slice::from_raw_parts_mut(output.ptr, required) })
}

/// The bytes of `part` that lie before and after `out`, and the range of `out` that holds the
/// rest.
///
/// # Safety
///
/// The bytes of `part` outside `out` are readable for the call, and `part` does not end past
/// the last address.
pub(crate) unsafe fn placed<'call>(part: Slice, output: MutSlice) -> Placed<'call> {
    let start = part.ptr.addr();
    let end = start.saturating_add(part.len);
    let out_start = output.ptr.addr();
    let out_end = out_start.saturating_add(output.len);
    let before_len = if start < out_start { end.min(out_start).saturating_sub(start) } else { 0 };
    let after_start = start.max(out_end);
    let after_len = end.saturating_sub(after_start);
    let inside_start = start.max(out_start);
    let inside_end = end.min(out_end);
    let within: ops::Range<usize> = if inside_start < inside_end {
        inside_start.saturating_sub(out_start)..inside_end.saturating_sub(out_start)
    } else {
        0..0
    };
    if part.len == 0 {
        return Placed::apart(&[]);
    }
    let before = if before_len == 0 {
        &[]
    } else {
        // SAFETY: these bytes start the part and end before the output; the caller guarantees they
        // are readable.
        unsafe { slice::from_raw_parts(part.ptr, before_len) }
    };
    let after = if after_len == 0 {
        &[]
    } else {
        let after_pointer = part.ptr.wrapping_add(after_start.saturating_sub(start));
        // SAFETY: these bytes end the part and start after the output; as above.
        unsafe { slice::from_raw_parts(after_pointer, after_len) }
    };
    Placed { before, within, after }
}
