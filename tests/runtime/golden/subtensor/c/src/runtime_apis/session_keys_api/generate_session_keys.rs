//! The runtime API method `SessionKeys::generate_session_keys`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::session_keys_api::generate_session_keys;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::sequence::Cursor;
use crate::{decode, status};

/// The C layout of the input of `SessionKeys::generate_session_keys`
/// (`BittensorMetalNodeSubtensorSessionKeysGenerateSessionKeysInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `seed`, of type `Option`.
    seed: Optional<Sequence<u8>>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "`BittensorMetalNodeSubtensorSessionKeysGenerateSessionKeysInput` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSessionKeysGenerateSessionKeysInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = generate_session_keys::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let seed = match unsafe { self.seed.get() }? {
            None => None,
            Some(inner) => {
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let values = unsafe { inner.view(lent) }?;
                Some(values)
            }
        };
        Ok(generate_session_keys::Input { seed })
    }
}

/// Writes the encoded inputs of `SessionKeys::generate_session_keys` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_session_keys_generate_session_keys_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 16;

/// Decodes the complete result of `SessionKeys::generate_session_keys`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_session_keys_generate_session_keys_decode(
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
    let decoded = generate_session_keys::decode(input).map_err(decode::sequence_status)?;
    let remaining = Slice { ptr: decoded.encoded.as_ptr(), len: decoded.encoded.len() };
    let cursor = Cursor::start(decoded.length, remaining);
    Ok(cursor)
}
