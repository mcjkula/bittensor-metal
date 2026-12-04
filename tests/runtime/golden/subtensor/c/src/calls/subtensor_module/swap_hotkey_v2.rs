//! The C export of the call `SubtensorModule::swap_hotkey_v2`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::swap_hotkey_v2;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call `SubtensorModule::swap_hotkey_v2`
/// (`BittensorMetalNodeSubtensorSubtensorModuleSwapHotkeyV2Arguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `new_hotkey`, of type `sp_core::crypto::AccountId32`.
    new_hotkey: AccountId32,
    /// The field `netuid`, of type `Option`.
    netuid: Optional<NetUid>,
    /// The field `keep_stake`, of type `bool`.
    keep_stake: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 70,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapHotkeyV2Arguments` is 70 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapHotkeyV2Arguments` is aligned to 2"
);

impl Mirror for Arguments {
    type Native<'call> = swap_hotkey_v2::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let hotkey = self.hotkey;
        let new_hotkey = self.new_hotkey;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let netuid = unsafe { self.netuid.get() }?.copied();
        let keep_stake = self.keep_stake;
        let _: bool = runtime_interface::input::check_bool(keep_stake)?;
        Ok(swap_hotkey_v2::Arguments { hotkey, new_hotkey, netuid, keep_stake })
    }
}

/// Writes the encoded call `SubtensorModule::swap_hotkey_v2` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_swap_hotkey_v2_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { crate::input::encode(arguments, output, output_written) })
}
