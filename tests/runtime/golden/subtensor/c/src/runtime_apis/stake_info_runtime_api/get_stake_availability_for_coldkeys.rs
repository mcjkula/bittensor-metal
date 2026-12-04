//! The runtime API method `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::runtime_apis::stake_info_runtime_api::get_stake_availability_for_coldkeys;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::sequence::Cursor;
use crate::{decode, status};

/// The C layout of the input of `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.
///
/// C type:
/// `BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeAvailabilityForColdkeysInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `coldkey_accounts`, of type `Vec<sp_core::crypto::AccountId32>`.
    coldkey_accounts: Sequence<AccountId32>,
    /// The field `netuids`, of type `Option`.
    netuids: Optional<Sequence<NetUid>>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 40 } else { 20 },
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeAvailabilityForColdkeysInput` is 40 bytes where a pointer is 8, and 20 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeAvailabilityForColdkeysInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = get_stake_availability_for_coldkeys::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let coldkey_accounts = unsafe { self.coldkey_accounts.view(lent) }?;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let netuids = match unsafe { self.netuids.get() }? {
            None => None,
            Some(inner) => {
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let values = unsafe { inner.view(lent) }?;
                Some(values)
            }
        };
        Ok(get_stake_availability_for_coldkeys::Input { coldkey_accounts, netuids })
    }
}

/// Writes the encoded inputs of `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys` to
/// `output`, and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_stake_info_runtime_api_get_stake_availability_for_coldkeys_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 788;

/// The result in the frozen C layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The field containing the sequence cursor.
    pub value: Cursor<TYPE_TAG>,
}

const _: () = assert!(
    size_of::<View>() == 5 * size_of::<usize>()
        && align_of::<View>() == align_of::<usize>()
        && core::mem::offset_of!(View, value) == 0,
    "the view has one cursor at offset zero",
);

/// Decodes the complete result of `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_stake_info_runtime_api_get_stake_availability_for_coldkeys_decode(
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
    let decoded =
        get_stake_availability_for_coldkeys::decode(input).map_err(decode::sequence_status)?;
    let remaining = Slice { ptr: decoded.encoded.as_ptr(), len: decoded.encoded.len() };
    let cursor = Cursor::start(decoded.length, remaining);
    Ok(View { value: cursor })
}
