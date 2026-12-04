//! The runtime API method `StakeInfoRuntimeApi::get_stake_fee`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::runtime_apis::stake_info_runtime_api::get_stake_fee::{
    self, OriginInputFields,
};

use crate::input::{self, Mirror, Optional};
use crate::{decode, status};

/// The C layout of the input of `StakeInfoRuntimeApi::get_stake_fee`
/// (`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeFeeInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `origin`, of type `Option`.
    origin: Optional<OriginInputFields>,
    /// The field `origin_coldkey_account`, of type `sp_core::crypto::AccountId32`.
    origin_coldkey_account: AccountId32,
    /// The field `destination`, of type `Option`.
    destination: Optional<OriginInputFields>,
    /// The field `destination_coldkey_account`, of type `sp_core::crypto::AccountId32`.
    destination_coldkey_account: AccountId32,
    /// The field `amount`, of type `u64`.
    amount: u64,
}

const _: () = assert!(
    size_of::<Input>() == 144,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeFeeInput` is 144 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeFeeInput` is aligned to 8"
);

impl Mirror for Input {
    type Native<'call> = get_stake_fee::Input;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let origin = unsafe { self.origin.get() }?.copied();
        let origin_coldkey_account = self.origin_coldkey_account;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let destination = unsafe { self.destination.get() }?.copied();
        let destination_coldkey_account = self.destination_coldkey_account;
        let amount = self.amount;
        Ok(get_stake_fee::Input {
            origin,
            origin_coldkey_account,
            destination,
            destination_coldkey_account,
            amount,
        })
    }
}

/// Writes the encoded inputs of `StakeInfoRuntimeApi::get_stake_fee` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_stake_info_runtime_api_get_stake_fee_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the result of `StakeInfoRuntimeApi::get_stake_fee`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_stake_info_runtime_api_get_stake_fee_decode(
    encoded: Slice,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, get_stake_fee::decode)
    })
}
