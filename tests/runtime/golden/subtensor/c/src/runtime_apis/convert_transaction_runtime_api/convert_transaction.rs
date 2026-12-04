//! The runtime API method `ConvertTransactionRuntimeApi::convert_transaction`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::convert_transaction_runtime_api::convert_transaction;

use crate::extrinsic::call::input_1095;
use crate::sequence::Cursor;
use crate::{decode, status};

/// Writes the encoded inputs of `ConvertTransactionRuntimeApi::convert_transaction` to
/// `output`, and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of its C input struct, and each object it
/// points to is valid for reads; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_convert_transaction_runtime_api_convert_transaction_encode(
    inputs: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input_1095::ENCODER.encode(inputs, output, output_written) })
}
/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 16;

/// The result in the frozen C layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsicView {
    /// The field containing the sequence cursor.
    pub value: Cursor<TYPE_TAG>,
}

const _: () = assert!(
    size_of::<SpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsicView>() == 5 * size_of::<usize>()
        && align_of::<SpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsicView>()
            == align_of::<usize>()
        && core::mem::offset_of!(SpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsicView, value)
            == 0,
    "the view has one cursor at offset zero",
);

/// The result in the frozen C layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The field containing the sequence cursor.
    pub value: SpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsicView,
}

const _: () = assert!(
    size_of::<View>() == 5 * size_of::<usize>()
        && align_of::<View>() == align_of::<usize>()
        && core::mem::offset_of!(View, value) == 0,
    "the view has one cursor at offset zero",
);

/// Decodes the complete result of `ConvertTransactionRuntimeApi::convert_transaction`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_convert_transaction_runtime_api_convert_transaction_decode(
    encoded: Slice,
    output_view: Option<NonNull<View>>,
) -> Status {
    // SAFETY: the caller lends readable input and an admitted output.
    status::from_result(unsafe { decode_output(encoded, output_view) })
}

/// Admits the output view and decodes the sequence.
///
/// # Safety
///
/// The caller lends readable input and an admitted output.
unsafe fn decode_output(encoded: Slice, output_view: Option<NonNull<View>>) -> Result<(), Status> {
    let Ok(output_view) = slice::aligned(output_view) else { return Err(Status::InvalidArgument) };
    // SAFETY: the caller lends readable input and an admitted output.
    unsafe { decode::read_output(encoded, output_view, decode_view) }
}

/// Opens the initial cursor after native decoding succeeds.
fn decode_view(input: &[u8]) -> Result<View, Status> {
    let decoded = convert_transaction::decode(input).map_err(decode::sequence_status)?;
    let remaining = Slice { ptr: decoded.encoded.as_ptr(), len: decoded.encoded.len() };
    let cursor = Cursor::start(decoded.length, remaining);
    Ok(View { value: SpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsicView { value: cursor } })
}
