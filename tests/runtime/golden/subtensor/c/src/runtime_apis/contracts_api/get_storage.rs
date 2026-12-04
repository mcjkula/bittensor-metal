//! The runtime API method `ContractsApi::get_storage`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::runtime_apis::contracts_api::get_storage;

use crate::input::{self, Mirror, Sequence};
use crate::registry::variants::contracts_api_get_storage::ResultKindRecord;
use crate::{decode, status};

/// The C layout of the input of `ContractsApi::get_storage`
/// (`BittensorMetalNodeSubtensorContractsApiGetStorageInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `address`, of type `sp_core::crypto::AccountId32`.
    address: AccountId32,
    /// The field `key`, of type `Vec<u8>`.
    key: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 48 } else { 40 },
    "`BittensorMetalNodeSubtensorContractsApiGetStorageInput` is 48 bytes where a pointer is 8, and 40 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorContractsApiGetStorageInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = get_storage::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let address = self.address;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let key = unsafe { self.key.view(lent) }?;
        Ok(get_storage::Input { address, key })
    }
}

/// Writes the encoded inputs of `ContractsApi::get_storage` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_contracts_api_get_storage_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `ContractsApi::get_storage`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_contracts_api_get_storage_decode(
    encoded: Slice,
    output_value: Option<NonNull<ResultKindRecord>>,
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
    output_value: Option<NonNull<ResultKindRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            get_storage::decode(input).map(ResultKindRecord::from)
        })
    }
}
