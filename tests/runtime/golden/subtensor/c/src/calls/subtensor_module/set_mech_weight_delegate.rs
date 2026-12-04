//! The C export of the call `SubtensorModule::set_mech_weight_delegate`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::set_mech_weight_delegate;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::set_mech_weight_delegate`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleSetMechWeightDelegateArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    mecid: MechId,
    /// The field `delegate`, of type `Option`.
    delegate: Optional<AccountId32>,
}

const _: () = assert!(
    size_of::<Arguments>() == 36,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetMechWeightDelegateArguments` is 36 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetMechWeightDelegateArguments` is aligned to 2"
);

impl Mirror for Arguments {
    type Native<'call> = set_mech_weight_delegate::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        let mecid = self.mecid;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let delegate = unsafe { self.delegate.get() }?.copied();
        Ok(set_mech_weight_delegate::Arguments { netuid, mecid, delegate })
    }
}

/// Writes the encoded call `SubtensorModule::set_mech_weight_delegate` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_set_mech_weight_delegate_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
