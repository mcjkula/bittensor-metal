//! The runtime API method `ContractsApi::upload_code`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::runtime_apis::contracts_api::upload_code;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::registry::pallet_contracts::wasm::determinism::Determinism;
use crate::registry::variants::contracts_api_upload_code::ResultKindRecord;
use crate::{decode, status};

/// The C layout of the input of `ContractsApi::upload_code`
/// (`BittensorMetalNodeSubtensorContractsApiUploadCodeInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `origin`, of type `sp_core::crypto::AccountId32`.
    origin: AccountId32,
    /// The field `code`, of type `Vec<u8>`.
    code: Sequence<u8>,
    /// The field `storage_deposit_limit`, of type `Option`.
    storage_deposit_limit: Optional<TaoBalance>,
    /// The field `determinism`, of type `pallet_contracts::wasm::Determinism`.
    determinism: Determinism,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 72 } else { 64 },
    "`BittensorMetalNodeSubtensorContractsApiUploadCodeInput` is 72 bytes where a pointer is 8, and 64 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorContractsApiUploadCodeInput` is aligned to 8"
);

impl Mirror for Input {
    type Native<'call> = upload_code::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let origin = self.origin;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let code = unsafe { self.code.view(lent) }?;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let storage_deposit_limit = unsafe { self.storage_deposit_limit.get() }?.copied();
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let determinism = unsafe { self.determinism.native(lent) }?;
        Ok(upload_code::Input { origin, code, storage_deposit_limit, determinism })
    }
}

/// Writes the encoded inputs of `ContractsApi::upload_code` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_contracts_api_upload_code_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `ContractsApi::upload_code`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_contracts_api_upload_code_decode(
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
            upload_code::decode(input).map(ResultKindRecord::from)
        })
    }
}
