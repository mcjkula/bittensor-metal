//! The runtime API method `EthereumRuntimeRPCApi::extrinsic_filter`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::ethereum_runtime_rpc_api::extrinsic_filter;

use crate::input::{self, Mirror, Sequence};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::sequence::Cursor;
use crate::{decode, status};

/// The C layout of the input of `EthereumRuntimeRPCApi::extrinsic_filter`
/// (`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiExtrinsicFilterInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `xts`, of type
    /// `Vec<fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic>`.
    xts: Sequence<UncheckedExtrinsic>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiExtrinsicFilterInput` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiExtrinsicFilterInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = extrinsic_filter::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.xts.admit(lent) }?;
        Ok(extrinsic_filter::Input { xts: &self.xts })
    }
}

/// Writes the encoded inputs of `EthereumRuntimeRPCApi::extrinsic_filter` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_ethereum_runtime_rpc_api_extrinsic_filter_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 578;

/// Decodes the complete result of `EthereumRuntimeRPCApi::extrinsic_filter`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_ethereum_runtime_rpc_api_extrinsic_filter_decode(
    encoded: Slice,
    output_view: Option<NonNull<Cursor<TYPE_TAG>>>,
) -> Status {
    // SAFETY: the caller lends readable input and an admitted output.
    status::from_result(unsafe { decode_output(encoded, output_view) })
}

/// Admits the output view and decodes the sequence.
///
/// # Safety
///
/// The caller lends readable input and an admitted output.
unsafe fn decode_output(
    encoded: Slice,
    output_view: Option<NonNull<Cursor<TYPE_TAG>>>,
) -> Result<(), Status> {
    let Ok(output_view) = slice::aligned(output_view) else { return Err(Status::InvalidArgument) };
    // SAFETY: the caller lends readable input and an admitted output.
    unsafe { decode::read_output(encoded, output_view, decode_view) }
}

/// Opens the initial cursor after native decoding succeeds.
fn decode_view(input: &[u8]) -> Result<Cursor<TYPE_TAG>, Status> {
    let decoded = extrinsic_filter::decode(input).map_err(decode::sequence_status)?;
    let remaining = Slice { ptr: decoded.encoded.as_ptr(), len: decoded.encoded.len() };
    let cursor = Cursor::start(decoded.length, remaining);
    Ok(cursor)
}
