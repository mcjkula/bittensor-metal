//! The JSON-RPC exports: request encoders, response and result decoders, the btauth/1 frames and
//! the hex text they share, with the header's carriers they take.

use core::ptr::NonNull;

use bittensor_rpc::json::reader::ParseError;
use bittensor_rpc::request::{Request, RequestError, StorageKeys};

use crate::admission;
use crate::crypto::ecdsa::H256;
use crate::range::Separated;
use crate::slice::{MutSlice, Slice, SliceSlice};
use crate::status::Status;

pub mod btauth;
pub mod evm;
pub mod hex;
pub mod request;
pub mod response;
pub mod results;
pub mod sequences;
#[cfg(test)]
mod tests;

/// The writable bytes of a request and where its length goes.
struct RequestOutput {
    /// The output slice.
    output: MutSlice,
    /// Evidence that `out` is separated from every other buffer of the call.
    separated: Separated,
    /// The out-parameter of the length.
    written: NonNull<usize>,
}

/// Storage keys a caller lends, each read as the bytes its slice lends.
#[derive(Debug, Clone, Copy)]
struct LentKeys<'call> {
    /// The slices, every one admitted.
    slices: &'call [Slice],
}

impl<'call> StorageKeys<'call> for LentKeys<'call> {
    fn count(&self) -> usize {
        self.slices.len()
    }

    fn key(&self, index: usize) -> Option<&'call [u8]> {
        let lent = *self.slices.get(index)?;
        // SAFETY: the export admitted every key's extent, and the caller lends its bytes.
        unsafe { admission::input(lent) }.ok()
    }
}

/// The status of a request that does not encode.
const fn request_status(failure: RequestError) -> Status {
    match failure {
        RequestError::InvalidAddress(_)
        | RequestError::InvalidKey
        | RequestError::LengthOverflow
        | RequestError::MalformedText => Status::InvalidArgument,
        RequestError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}

/// The status of a result that is not of its form.
const fn result_status(failure: ParseError) -> Status {
    match failure {
        ParseError::Malformed => Status::RpcResultMalformed,
        ParseError::NestingTooDeep => Status::RpcNestingTooDeep,
    }
}

/// The slice that lends `bytes` back to the caller.
const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// Admits the output of a request: a null or overflowing `out_written` is an invalid argument.
fn request_output(
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
    separated: Separated,
) -> Result<RequestOutput, Status> {
    let written = admission::admitted(out_written)?;
    Ok(RequestOutput { output, separated, written })
}

/// Encodes `request` into the output when it fits and writes its length; a request that does not
/// encode leaves both unchanged.
///
/// # Safety
///
/// `output.out` and `output.written` are valid for writes and separated from every other buffer of
/// the call.
// reason: stack-frame barrier keeping `Plan` (100 bytes) out of `bittensor_rpc::evm::call_request` on
// early-rejection calls on Cortex-M33.
#[inline(never)]
unsafe fn finish(request: &Request<'_>, output: &mut RequestOutput) -> Result<(), Status> {
    let plan = request.measure().map_err(request_status)?;
    let needed = plan.len();
    if output.output.len < needed {
        // SAFETY: the caller guarantees the out-parameter is valid and separated.
        unsafe { admission::put(output.written, needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the caller lends `output.out` exclusively, separated from every other buffer, and
    // `output.out.len >= needed`.
    let target = unsafe { admission::output_zeroed(output.output, needed, output.separated) }?;
    let fits = plan.write(target).is_some();
    // SAFETY: the caller guarantees the out-parameter is valid and separated.
    unsafe { admission::put(output.written, needed) };
    if fits { Ok(()) } else { Err(Status::OutputTooSmall) }
}

/// The block hash `at` addresses, when it is not null.
///
/// # Safety
///
/// `at`, when not null, is valid for reads for `'call`.
unsafe fn optional_hash<'call>(
    at: Option<NonNull<H256>>,
) -> Option<&'call [u8; bittensor_rpc::request::HASH_BYTES]> {
    let pointer = at?;
    // SAFETY: the caller guarantees the read is valid for `'call`; `H256` has alignment 1.
    Some(&unsafe { pointer.as_ref() }.bytes)
}

/// The slices `keys` lends: the descriptors aligned and admitted, then every key's bytes
/// admitted.
///
/// # Safety
///
/// The descriptors and the bytes they lend, when there are any, are readable for the call.
unsafe fn lent_keys<'call>(keys: SliceSlice) -> Result<LentKeys<'call>, Status> {
    // SAFETY: the caller lends the descriptors for the call.
    let slices = unsafe { admission::admitted_slice(keys.ptr, keys.len) }?;
    for &key in slices {
        // SAFETY: the caller lends every key's bytes for the call.
        let _: &[u8] = unsafe { admission::input(key) }?;
    }
    Ok(LentKeys { slices })
}
