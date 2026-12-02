//! The hex text exports: lowercase digits out, digits with an optional `0x` in.

use core::ptr::NonNull;

use rpc::json::hex::{self, DecodeError, EncodeError};

use crate::admission;
use crate::range::Extent;
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

/// Writes the lowercase hex digits of `value`, without a prefix, to the start of `out` and their
/// count to `out_written`; on a short `out` only `out_written` changes, to the count.
///
/// # Safety
///
/// `value` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_hex_encode(
    value: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode(value, output, out_written) })
}

/// Writes the bytes of the hex digits `text`, after an optional `0x`, to the start of `out` and
/// their count to `out_written`; on a short `out` only `out_written` changes, to the count.
///
/// # Safety
///
/// `text` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_hex_decode(
    text: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode(text, output, out_written) })
}

/// [`bittensor_metal_rpc_hex_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_hex_encode`].
unsafe fn encode(
    value: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated =
        admission::separate([output.extent(), Extent::pointee(out_written)], [value.extent()])?;
    // SAFETY: the caller lends `value` for the call.
    let bytes = unsafe { admission::input(value) }?;
    let output = crate::rpc::request_output(output, out_written, separated)?;
    let needed = hex::encoded_len(bytes.len()).ok_or(Status::InvalidArgument)?;
    if output.output.len < needed {
        // SAFETY: the out-parameter is admitted and separated from the other buffers.
        unsafe { admission::put(output.written, needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the caller lends `output.out` exclusively, separated from the input, and it holds
    // `needed` bytes.
    let target = unsafe { admission::output_zeroed(output.output, needed, output.separated) }?;
    let result = hex::encode(bytes, target);
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(output.written, needed) };
    match result {
        Ok(_) => Ok(()),
        Err(EncodeError::OutputTooSmall) => Err(Status::OutputTooSmall),
    }
}

/// [`bittensor_metal_rpc_hex_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_hex_decode`].
unsafe fn decode(
    text: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated =
        admission::separate([output.extent(), Extent::pointee(out_written)], [text.extent()])?;
    // SAFETY: the caller lends `text` for the call.
    let digits = unsafe { admission::input(text) }?;
    let output = crate::rpc::request_output(output, out_written, separated)?;
    let needed = hex::decoded_len(digits).ok_or(Status::RpcResultMalformed)?;
    if output.output.len < needed {
        // SAFETY: the out-parameter is admitted and separated from the other buffers.
        unsafe { admission::put(output.written, needed) };
        return Err(Status::OutputTooSmall);
    }
    if !hex::digits(digits).iter().all(u8::is_ascii_hexdigit) {
        return Err(Status::RpcResultMalformed);
    }
    // SAFETY: the caller lends `output.out` exclusively, separated from the input, and it holds
    // `needed` bytes.
    let target = unsafe { admission::output_zeroed(output.output, needed, output.separated) }?;
    match hex::decode(digits, target) {
        Ok(_) => {
            // SAFETY: the out-parameter is admitted and separated from the other buffers.
            unsafe { admission::put(output.written, needed) };
            Ok(())
        }
        Err(DecodeError::OutputTooSmall) => {
            // SAFETY: as above.
            unsafe { admission::put(output.written, needed) };
            Err(Status::OutputTooSmall)
        }
        Err(DecodeError::Malformed) => Err(Status::RpcResultMalformed),
    }
}
