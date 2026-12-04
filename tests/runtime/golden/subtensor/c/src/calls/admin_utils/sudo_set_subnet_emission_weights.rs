//! The C export of the call `AdminUtils::sudo_set_subnet_emission_weights`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_set_subnet_emission_weights;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `AdminUtils::sudo_set_subnet_emission_weights`.
///
/// C type: `BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `uids`, of type `Vec<u16>`.
    uids: Sequence<u16>,
    /// The field `values`, of type `Vec<u64>`.
    values: Sequence<u64>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 40 } else { 20 },
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsArguments` is 40 bytes where a pointer is 8, and 20 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = sudo_set_subnet_emission_weights::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let uids = unsafe { self.uids.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let values = unsafe { self.values.view(lent) }?;
        Ok(sudo_set_subnet_emission_weights::Arguments { netuid, uids, values })
    }
}

/// Writes the encoded call `AdminUtils::sudo_set_subnet_emission_weights` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_set_subnet_emission_weights_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
