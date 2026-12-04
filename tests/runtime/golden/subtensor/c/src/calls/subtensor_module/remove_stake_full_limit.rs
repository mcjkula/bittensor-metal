//! The C export of the call `SubtensorModule::remove_stake_full_limit`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::remove_stake_full_limit;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::remove_stake_full_limit`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleRemoveStakeFullLimitArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `limit_price`, of type `Option`.
    limit_price: Optional<TaoBalance>,
}

const _: () = assert!(
    size_of::<Arguments>() == 56,
    "`BittensorMetalNodeSubtensorSubtensorModuleRemoveStakeFullLimitArguments` is 56 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleRemoveStakeFullLimitArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = remove_stake_full_limit::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let hotkey = self.hotkey;
        let netuid = self.netuid;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let limit_price = unsafe { self.limit_price.get() }?.copied();
        Ok(remove_stake_full_limit::Arguments { hotkey, netuid, limit_price })
    }
}

/// Writes the encoded call `SubtensorModule::remove_stake_full_limit` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_remove_stake_full_limit_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
