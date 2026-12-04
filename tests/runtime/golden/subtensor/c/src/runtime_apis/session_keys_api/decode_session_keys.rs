//! The runtime API method `SessionKeys::decode_session_keys`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::session_keys_api::decode_session_keys;

use crate::input::{self, Mirror, Sequence};
use crate::registry::variants::session_keys_decode_session_keys::OptionKindRecord;
use crate::{decode, status};

/// The C layout of the input of `SessionKeys::decode_session_keys`
/// (`BittensorMetalNodeSubtensorSessionKeysDecodeSessionKeysInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `encoded`, of type `Vec<u8>`.
    encoded: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorSessionKeysDecodeSessionKeysInput` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSessionKeysDecodeSessionKeysInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = decode_session_keys::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let encoded = unsafe { self.encoded.view(lent) }?;
        Ok(decode_session_keys::Input { encoded })
    }
}

/// Writes the encoded inputs of `SessionKeys::decode_session_keys` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_session_keys_decode_session_keys_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `SessionKeys::decode_session_keys`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_session_keys_decode_session_keys_decode(
    encoded: Slice,
    output_value: Option<NonNull<OptionKindRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<OptionKindRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            decode_session_keys::decode(input).map(OptionKindRecord::from)
        })
    }
}
