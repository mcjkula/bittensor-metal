//! The runtime API method `ContractsApi::instantiate`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::runtime_apis::contracts_api::instantiate;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::registry::pallet_contracts::primitives::code::Code;
use crate::registry::records::contracts_api_instantiate::ContractResultRecord;
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::{decode, status};

/// The C layout of the input of `ContractsApi::instantiate`
/// (`BittensorMetalNodeSubtensorContractsApiInstantiateInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `origin`, of type `sp_core::crypto::AccountId32`.
    origin: AccountId32,
    /// The field `value`, of type `subtensor_runtime_common::currency::TaoBalance`.
    value: TaoBalance,
    /// The field `gas_limit`, of type `Option`.
    gas_limit: Optional<Weight>,
    /// The field `storage_deposit_limit`, of type `Option`.
    storage_deposit_limit: Optional<TaoBalance>,
    /// The field `code`, of type `pallet_contracts::primitives::Code`.
    code: Code,
    /// The field `data`, of type `Vec<u8>`.
    data: Sequence<u8>,
    /// The field `salt`, of type `Vec<u8>`.
    salt: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 152 } else { 136 },
    "`BittensorMetalNodeSubtensorContractsApiInstantiateInput` is 152 bytes where a pointer is 8, and 136 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorContractsApiInstantiateInput` is aligned to 8"
);

impl Mirror for Input {
    type Native<'call> = instantiate::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let origin = self.origin;
        let value = self.value;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let gas_limit = match unsafe { self.gas_limit.get() }? {
            None => None,
            Some(inner) => {
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                Some(unsafe { inner.native(lent) }?)
            }
        };
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let storage_deposit_limit = unsafe { self.storage_deposit_limit.get() }?.copied();
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let code = unsafe { self.code.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let data = unsafe { self.data.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let salt = unsafe { self.salt.view(lent) }?;
        Ok(instantiate::Input { origin, value, gas_limit, storage_deposit_limit, code, data, salt })
    }
}

/// Writes the encoded inputs of `ContractsApi::instantiate` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_contracts_api_instantiate_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `ContractsApi::instantiate`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_contracts_api_instantiate_decode(
    encoded: Slice,
    output_value: Option<NonNull<ContractResultRecord>>,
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
    output_value: Option<NonNull<ContractResultRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            instantiate::decode(input).map(ContractResultRecord::from)
        })
    }
}
