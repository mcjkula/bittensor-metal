//! The C export of the call `SubtensorModule::set_gamma_deposit_daily_spend_cap`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::set_gamma_deposit_daily_spend_cap;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::set_gamma_deposit_daily_spend_cap`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleSetGammaDepositDailySpendCapArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `daily_spend_cap`, of type `Option`.
    daily_spend_cap: Optional<GammaBalance>,
}

const _: () = assert!(
    size_of::<Arguments>() == 56,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetGammaDepositDailySpendCapArguments` is 56 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetGammaDepositDailySpendCapArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = set_gamma_deposit_daily_spend_cap::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let hotkey = self.hotkey;
        let netuid = self.netuid;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let daily_spend_cap = unsafe { self.daily_spend_cap.get() }?.copied();
        Ok(set_gamma_deposit_daily_spend_cap::Arguments { hotkey, netuid, daily_spend_cap })
    }
}

/// Writes the encoded call `SubtensorModule::set_gamma_deposit_daily_spend_cap` to `output`,
/// and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_set_gamma_deposit_daily_spend_cap_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
