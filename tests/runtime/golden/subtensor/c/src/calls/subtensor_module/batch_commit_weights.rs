//! The C export of the call `SubtensorModule::batch_commit_weights`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::batch_commit_weights;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::batch_commit_weights`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleBatchCommitWeightsArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuids`, of type `Vec<Compact<subtensor_runtime_common::NetUid>>`.
    netuids: Sequence<NetUid>,
    /// The field `commit_hashes`, of type `Vec<primitive_types::H256>`.
    commit_hashes: Sequence<h256::H256>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 32 } else { 16 },
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchCommitWeightsArguments` is 32 bytes where a pointer is 8, and 16 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchCommitWeightsArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = batch_commit_weights::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let netuids = unsafe { self.netuids.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let commit_hashes = unsafe { self.commit_hashes.view(lent) }?;
        Ok(batch_commit_weights::Arguments { netuids, commit_hashes })
    }
}

/// Writes the encoded call `SubtensorModule::batch_commit_weights` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_batch_commit_weights_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
