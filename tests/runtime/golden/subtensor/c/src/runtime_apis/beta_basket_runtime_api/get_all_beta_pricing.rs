//! The runtime API method `BetaBasketRuntimeApi::get_all_beta_pricing`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::runtime_apis::beta_basket_runtime_api::get_all_beta_pricing;

use crate::input::{self, Mirror, Optional};
use crate::registry::pallet_subtensor::rpc_info::basket_info::beta_pricing_page::BetaPricingPageRecord;
use crate::{decode, status};

/// The C layout of the input of `BetaBasketRuntimeApi::get_all_beta_pricing`
/// (`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetAllBetaPricingInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `start_after`, of type `Option`.
    start_after: Optional<AccountId32>,
    /// The field `limit`, of type `u32`.
    limit: u32,
}

const _: () = assert!(
    size_of::<Input>() == 40,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetAllBetaPricingInput` is 40 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 4,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetAllBetaPricingInput` is aligned to 4"
);

impl Mirror for Input {
    type Native<'call> = get_all_beta_pricing::Input;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let start_after = unsafe { self.start_after.get() }?.copied();
        let limit = self.limit;
        Ok(get_all_beta_pricing::Input { start_after, limit })
    }
}

/// Writes the encoded inputs of `BetaBasketRuntimeApi::get_all_beta_pricing` to `output`, and
/// the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_beta_basket_runtime_api_get_all_beta_pricing_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `BetaBasketRuntimeApi::get_all_beta_pricing`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_beta_basket_runtime_api_get_all_beta_pricing_decode(
    encoded: Slice,
    output_value: Option<NonNull<BetaPricingPageRecord>>,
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
    output_value: Option<NonNull<BetaPricingPageRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            get_all_beta_pricing::decode(input).map(BetaPricingPageRecord::from)
        })
    }
}
