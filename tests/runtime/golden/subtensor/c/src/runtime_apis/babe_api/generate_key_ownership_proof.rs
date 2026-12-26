//! The runtime API method `BabeApi::generate_key_ownership_proof`.

use core::ptr::NonNull;

use c::range::{self, Extent};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::babe_api::generate_key_ownership_proof::{self, Input};
use scale::output::EncodeError;

use crate::sequence::Cursor;
use crate::{decode, status};

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 16;

/// The result in the frozen C layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SpConsensusBabeOpaqueKeyOwnershipProofView {
    /// The field containing the sequence cursor.
    pub value: Cursor<TYPE_TAG>,
}

const _: () = assert!(
    size_of::<SpConsensusBabeOpaqueKeyOwnershipProofView>() == 5 * size_of::<usize>()
        && align_of::<SpConsensusBabeOpaqueKeyOwnershipProofView>() == align_of::<usize>()
        && core::mem::offset_of!(SpConsensusBabeOpaqueKeyOwnershipProofView, value) == 0,
    "the view has one cursor at offset zero",
);

/// The C result of decoding an optional sequence.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The SCALE variant tag.
    pub kind: u8,
    /// The initialized bytes before the aligned cursor.
    pub padding: [u8; size_of::<usize>() - 1],
    /// The cursor of the present value.
    pub value: SpConsensusBabeOpaqueKeyOwnershipProofView,
}

const _: () = assert!(
    size_of::<View>() == 6 * size_of::<usize>()
        && align_of::<View>() == align_of::<usize>()
        && core::mem::offset_of!(View, value) == size_of::<usize>(),
    "the option tag and its cursor",
);

/// Decodes the complete result of `BabeApi::generate_key_ownership_proof`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_babe_api_generate_key_ownership_proof_decode(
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
    let decoded = generate_key_ownership_proof::decode(input).map_err(decode::sequence_status)?;
    let (kind, cursor) = match decoded {
        Some(decoded) => (1, Cursor::start_bytes(decoded.encoded)),
        None => (0, Cursor::INACTIVE),
    };
    Ok(View {
        kind,
        padding: [0; size_of::<usize>() - 1],
        value: SpConsensusBabeOpaqueKeyOwnershipProofView { value: cursor },
    })
}
/// Encodes the inputs of `BabeApi::generate_key_ownership_proof`. Reports the required length
/// on success or insufficient capacity.
///
/// # Safety
///
/// `inputs`, when admitted, is valid for a read of one [`Input`]. `output`, when admitted, is
/// valid for writes of its length. `output_written`, when admitted, is valid for a write of one
/// `usize`. Nothing else accesses the outputs or writes the inputs during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_babe_api_generate_key_ownership_proof_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees all pointers under the function contract.
    status::from_result(unsafe { encode_inputs(inputs, output, output_written) })
}

/// Admits the pointers and encodes the inputs.
///
/// # Safety
///
/// The caller guarantees all pointers under the export contract.
unsafe fn encode_inputs(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let Ok(inputs) = slice::aligned(inputs) else { return Err(Status::InvalidArgument) };
    let output_written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let separated = range::admit(
        [output.extent(), Extent::pointee(Some(output_written))],
        [Extent::pointee(Some(inputs))],
    )
    .map_err(Status::ranges)?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read.
    let inputs = unsafe { inputs.read() };
    let required = Input::ENCODED_BYTES;
    let result = if output.len < required {
        Err(Status::OutputTooSmall)
    } else {
        // SAFETY: the output is separated from every input and the caller guarantees the write.
        let target =
            unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
        match inputs.encode_into(target) {
            Ok(_) => Ok(()),
            Err(EncodeError::OutputTooSmall) => Err(Status::OutputTooSmall),
        }
    };
    // SAFETY: the slot is admitted and the caller guarantees the write.
    unsafe { output_written.write_unaligned(required) };
    result
}
