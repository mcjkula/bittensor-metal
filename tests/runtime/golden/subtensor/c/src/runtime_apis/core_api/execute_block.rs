//! The runtime API method `Core::execute_block`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::core_api::execute_block;

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::generic::block::Block;
use crate::{decode, status};

/// The C layout of the input of `Core::execute_block`
/// (`BittensorMetalNodeSubtensorCoreExecuteBlockInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `block`, of type `sp_runtime::generic::block::Block`.
    block: Block,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 136 } else { 116 },
    "`BittensorMetalNodeSubtensorCoreExecuteBlockInput` is 136 bytes where a pointer is 8, and 116 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorCoreExecuteBlockInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = execute_block::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let block = unsafe { self.block.native(lent) }?;
        Ok(execute_block::Input { block })
    }
}

/// Writes the encoded inputs of `Core::execute_block` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_core_execute_block_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the result of `Core::execute_block`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_core_execute_block_decode(
    encoded: Slice,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode::read_unit(encoded, execute_block::decode) })
}
