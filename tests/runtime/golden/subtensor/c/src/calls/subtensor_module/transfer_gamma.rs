//! The C export of the call `SubtensorModule::transfer_gamma`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::transfer_gamma;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call `SubtensorModule::transfer_gamma`
/// (`BittensorMetalNodeSubtensorSubtensorModuleTransferGammaArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `destination_coldkey`, of type `sp_core::crypto::AccountId32`.
    destination_coldkey: AccountId32,
    /// The field `origin_hotkey`, of type `Option`.
    origin_hotkey: Optional<AccountId32>,
    /// The field `destination_hotkey`, of type `Option`.
    destination_hotkey: Optional<AccountId32>,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `amount`, of type `subtensor_runtime_common::currency::GammaBalance`.
    amount: GammaBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 112,
    "`BittensorMetalNodeSubtensorSubtensorModuleTransferGammaArguments` is 112 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleTransferGammaArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = transfer_gamma::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let destination_coldkey = self.destination_coldkey;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let origin_hotkey = unsafe { self.origin_hotkey.get() }?.copied();
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let destination_hotkey = unsafe { self.destination_hotkey.get() }?.copied();
        let netuid = self.netuid;
        let amount = self.amount;
        Ok(transfer_gamma::Arguments {
            destination_coldkey,
            origin_hotkey,
            destination_hotkey,
            netuid,
            amount,
        })
    }
}

/// Writes the encoded call `SubtensorModule::transfer_gamma` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_transfer_gamma_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
