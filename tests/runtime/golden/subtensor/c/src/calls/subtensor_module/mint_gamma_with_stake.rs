//! The C export of the call `SubtensorModule::mint_gamma_with_stake`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::mint_gamma_with_stake;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::mint_gamma_with_stake`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleMintGammaWithStakeArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `origin_hotkey`, of type `sp_core::crypto::AccountId32`.
    origin_hotkey: AccountId32,
    /// The field `destination_hotkey`, of type `sp_core::crypto::AccountId32`.
    destination_hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `alpha_amount`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    alpha_amount: AlphaBalance,
    /// The field `min_amount_out`, of type `subtensor_runtime_common::currency::GammaBalance`.
    min_amount_out: GammaBalance,
    /// The field `daily_spend_cap`, of type `Option`.
    daily_spend_cap: Optional<GammaBalance>,
}

const _: () = assert!(
    size_of::<Arguments>() == 104,
    "`BittensorMetalNodeSubtensorSubtensorModuleMintGammaWithStakeArguments` is 104 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleMintGammaWithStakeArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = mint_gamma_with_stake::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let origin_hotkey = self.origin_hotkey;
        let destination_hotkey = self.destination_hotkey;
        let netuid = self.netuid;
        let alpha_amount = self.alpha_amount;
        let min_amount_out = self.min_amount_out;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let daily_spend_cap = unsafe { self.daily_spend_cap.get() }?.copied();
        Ok(mint_gamma_with_stake::Arguments {
            origin_hotkey,
            destination_hotkey,
            netuid,
            alpha_amount,
            min_amount_out,
            daily_spend_cap,
        })
    }
}

/// Writes the encoded call `SubtensorModule::mint_gamma_with_stake` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_mint_gamma_with_stake_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
