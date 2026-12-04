//! The C export of the call `SubtensorModule::commit_timelocked_mechanism_weights_for`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::commit_timelocked_mechanism_weights_for;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::commit_timelocked_mechanism_weights_for`.
///
/// C type:
/// `BittensorMetalNodeSubtensorSubtensorModuleCommitTimelockedMechanismWeightsForArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    mecid: MechId,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `commit`, of type `bounded_collections::bounded_vec::BoundedVec`.
    commit: Sequence<u8>,
    /// The field `reveal_round`, of type `u64`.
    reveal_round: u64,
    /// The field `commit_reveal_version`, of type `u16`.
    commit_reveal_version: u16,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 72 } else { 64 },
    "`BittensorMetalNodeSubtensorSubtensorModuleCommitTimelockedMechanismWeightsForArguments` is 72 bytes where a pointer is 8, and 64 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleCommitTimelockedMechanismWeightsForArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = commit_timelocked_mechanism_weights_for::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        let mecid = self.mecid;
        let hotkey = self.hotkey;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let commit = unsafe { self.commit.view(lent) }?;
        let reveal_round = self.reveal_round;
        let commit_reveal_version = self.commit_reveal_version;
        Ok(commit_timelocked_mechanism_weights_for::Arguments {
            netuid,
            mecid,
            hotkey,
            commit,
            reveal_round,
            commit_reveal_version,
        })
    }
}

/// Writes the encoded call `SubtensorModule::commit_timelocked_mechanism_weights_for` to
/// `output`, and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_commit_timelocked_mechanism_weights_for_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
