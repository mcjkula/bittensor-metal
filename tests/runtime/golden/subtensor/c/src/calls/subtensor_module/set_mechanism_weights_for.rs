//! The C export of the call `SubtensorModule::set_mechanism_weights_for`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::set_mechanism_weights_for;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::set_mechanism_weights_for`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleSetMechanismWeightsForArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    mecid: MechId,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `dests`, of type `Vec<u16>`.
    dests: Sequence<u16>,
    /// The field `weights`, of type `Vec<u16>`.
    weights: Sequence<u16>,
    /// The field `version_key`, of type `u64`.
    version_key: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 80 } else { 64 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetMechanismWeightsForArguments` is 80 bytes where a pointer is 8, and 64 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetMechanismWeightsForArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = set_mechanism_weights_for::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        let mecid = self.mecid;
        let hotkey = self.hotkey;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let dests = unsafe { self.dests.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let weights = unsafe { self.weights.view(lent) }?;
        let version_key = self.version_key;
        Ok(set_mechanism_weights_for::Arguments {
            netuid,
            mecid,
            hotkey,
            dests,
            weights,
            version_key,
        })
    }
}

/// Writes the encoded call `SubtensorModule::set_mechanism_weights_for` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_set_mechanism_weights_for_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
