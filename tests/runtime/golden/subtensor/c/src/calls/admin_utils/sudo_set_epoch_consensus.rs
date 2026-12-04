//! The C export of the call `AdminUtils::sudo_set_epoch_consensus`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_set_epoch_consensus;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror};
use crate::registry::pallet_subtensor::pallet::epoch_consensus::EpochConsensus;
use crate::status;

/// The C layout of the input of the arguments of the call
/// `AdminUtils::sudo_set_epoch_consensus`.
///
/// C type: `BittensorMetalNodeSubtensorAdminUtilsSudoSetEpochConsensusArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `mode`, of type `pallet_subtensor::pallet::EpochConsensus`.
    mode: EpochConsensus,
}

const _: () = assert!(
    size_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetEpochConsensusArguments` is 4 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetEpochConsensusArguments` is aligned to 2"
);

impl Mirror for Arguments {
    type Native<'call> = sudo_set_epoch_consensus::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let mode = unsafe { self.mode.native(lent) }?;
        Ok(sudo_set_epoch_consensus::Arguments { netuid, mode })
    }
}

/// Writes the encoded call `AdminUtils::sudo_set_epoch_consensus` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_set_epoch_consensus_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
