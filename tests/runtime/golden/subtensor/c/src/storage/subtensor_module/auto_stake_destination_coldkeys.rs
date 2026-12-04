//! The C storage interface of `SubtensorModule::AutoStakeDestinationColdkeys`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::auto_stake_destination_coldkeys::{self, Key};

use crate::sequence::Cursor;
use crate::{decode, status, storage};

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 157;

/// Decodes the complete result of `SubtensorModule::AutoStakeDestinationColdkeys`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_auto_stake_destination_coldkeys_decode(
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
    let decoded =
        auto_stake_destination_coldkeys::decode(input).map_err(decode::sequence_status)?;
    let remaining = Slice { ptr: decoded.encoded.as_ptr(), len: decoded.encoded.len() };
    let cursor = Cursor::start(decoded.length, remaining);
    Ok(cursor)
}
/// Writes the storage key of `SubtensorModule::AutoStakeDestinationColdkeys` and reports its
/// length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_auto_stake_destination_coldkeys_encode(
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
            auto_stake_destination_coldkeys::encode_into,
            auto_stake_destination_coldkeys::KEY_BYTES,
            output,
            output_written,
        )
    }
}
