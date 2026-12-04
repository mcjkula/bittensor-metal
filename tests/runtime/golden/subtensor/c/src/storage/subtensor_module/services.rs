//! The C storage interface of `SubtensorModule::Services`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::services::{self, Key};

use crate::sequence::Cursor;
use crate::{decode, status, storage};

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 16;

/// The result in the frozen C layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorPalletEventViewServiceSetUrlView {
    /// The field containing the sequence cursor.
    pub value: Cursor<TYPE_TAG>,
}

const _: () = assert!(
    size_of::<PalletSubtensorPalletEventViewServiceSetUrlView>() == 5 * size_of::<usize>()
        && align_of::<PalletSubtensorPalletEventViewServiceSetUrlView>() == align_of::<usize>()
        && core::mem::offset_of!(PalletSubtensorPalletEventViewServiceSetUrlView, value) == 0,
    "the view has one cursor at offset zero",
);

/// The result in the frozen C layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The field containing the sequence cursor.
    pub url: PalletSubtensorPalletEventViewServiceSetUrlView,
}

const _: () = assert!(
    size_of::<View>() == 5 * size_of::<usize>()
        && align_of::<View>() == align_of::<usize>()
        && core::mem::offset_of!(View, url) == 0,
    "the view has one cursor at offset zero",
);

/// Decodes the complete result of `SubtensorModule::Services`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_services_decode(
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
    let decoded = services::decode(input).map_err(decode::sequence_status)?;
    let remaining = Slice { ptr: decoded.encoded.as_ptr(), len: decoded.encoded.len() };
    let cursor = Cursor::start(decoded.length, remaining);
    Ok(View { url: PalletSubtensorPalletEventViewServiceSetUrlView { value: cursor } })
}
/// Writes the storage key of `SubtensorModule::Services` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_services_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the key and the two destinations.
    status::from_result(unsafe { encode_key(key, output, output_written) })
}

/// Admits the key and outputs, then writes the encoded storage key.
///
/// # Safety
///
/// The caller lends the key and both destinations.
unsafe fn encode_key(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the key and the two destinations.
    unsafe {
        storage::write_map_key(
            key,
            services::encode_into,
            services::KEY_BYTES,
            output,
            output_written,
        )
    }
}
