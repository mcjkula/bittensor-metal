//! The C export of the call `SubtensorModule::batch_reveal_weights`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::batch_reveal_weights;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::batch_reveal_weights`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `uids_list`, of type `Vec<Vec<u16>>`.
    uids_list: Sequence<Sequence<u16>>,
    /// The field `values_list`, of type `Vec<Vec<u16>>`.
    values_list: Sequence<Sequence<u16>>,
    /// The field `salts_list`, of type `Vec<Vec<u16>>`.
    salts_list: Sequence<Sequence<u16>>,
    /// The field `version_keys`, of type `Vec<u64>`.
    version_keys: Sequence<u64>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 72 } else { 36 },
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsArguments` is 72 bytes where a pointer is 8, and 36 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = batch_reveal_weights::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.uids_list.admit(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.values_list.admit(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.salts_list.admit(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let version_keys = unsafe { self.version_keys.view(lent) }?;
        Ok(batch_reveal_weights::Arguments {
            netuid,
            uids_list: &self.uids_list,
            values_list: &self.values_list,
            salts_list: &self.salts_list,
            version_keys,
        })
    }
}

/// Writes the encoded call `SubtensorModule::batch_reveal_weights` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_batch_reveal_weights_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
