//! The C storage interface of `SubtensorModule::AlphaV2MapLastKey`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::alpha_v2_map_last_key;

use crate::sequence::Cursor;
use crate::{decode, status, storage};

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 16;

/// The C result of decoding an optional sequence.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The SCALE variant tag.
    pub kind: u8,
    /// The initialized bytes before the aligned cursor.
    pub padding: [u8; size_of::<usize>() - 1],
    /// The cursor of the present value.
    pub value: Cursor<TYPE_TAG>,
}

const _: () = assert!(
    size_of::<View>() == 6 * size_of::<usize>()
        && align_of::<View>() == align_of::<usize>()
        && core::mem::offset_of!(View, value) == size_of::<usize>(),
    "the option tag and its cursor",
);

/// Decodes the complete result of `SubtensorModule::AlphaV2MapLastKey`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_alpha_v2_map_last_key_decode(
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
    let decoded = alpha_v2_map_last_key::decode(input).map_err(decode::sequence_status)?;
    let (kind, cursor) = match decoded {
        Some(decoded) => (1, Cursor::start_bytes(decoded.encoded)),
        None => (0, Cursor::INACTIVE),
    };
    Ok(View { kind, padding: [0; size_of::<usize>() - 1], value: cursor })
}
/// Writes the storage key of `SubtensorModule::AlphaV2MapLastKey` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_alpha_v2_map_last_key_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            alpha_v2_map_last_key::encode_into,
            alpha_v2_map_last_key::KEY.len(),
            output,
            output_written,
        )
    })
}
