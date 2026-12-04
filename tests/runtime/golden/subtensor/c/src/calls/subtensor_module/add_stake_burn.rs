//! The C export of the call `SubtensorModule::add_stake_burn`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::add_stake_burn;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call `SubtensorModule::add_stake_burn`
/// (`BittensorMetalNodeSubtensorSubtensorModuleAddStakeBurnArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `amount`, of type `subtensor_runtime_common::currency::TaoBalance`.
    amount: TaoBalance,
    /// The field `limit`, of type `Option`.
    limit: Optional<TaoBalance>,
}

const _: () = assert!(
    size_of::<Arguments>() == 64,
    "`BittensorMetalNodeSubtensorSubtensorModuleAddStakeBurnArguments` is 64 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleAddStakeBurnArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = add_stake_burn::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let hotkey = self.hotkey;
        let netuid = self.netuid;
        let amount = self.amount;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let limit = unsafe { self.limit.get() }?.copied();
        Ok(add_stake_burn::Arguments { hotkey, netuid, amount, limit })
    }
}

/// Writes the encoded call `SubtensorModule::add_stake_burn` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_add_stake_burn_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
