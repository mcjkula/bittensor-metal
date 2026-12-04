//! The runtime API method `EthereumRuntimeRPCApi::initialize_pending_block`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::ethereum_runtime_rpc_api::initialize_pending_block;

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::generic::header::Header;
use crate::{decode, status};

/// The C layout of the input of `EthereumRuntimeRPCApi::initialize_pending_block`
/// (`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiInitializePendingBlockInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `header`, of type `sp_runtime::generic::header::Header`.
    header: Header,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 120 } else { 108 },
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiInitializePendingBlockInput` is 120 bytes where a pointer is 8, and 108 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiInitializePendingBlockInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = initialize_pending_block::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let header = unsafe { self.header.native(lent) }?;
        Ok(initialize_pending_block::Input { header })
    }
}

/// Writes the encoded inputs of `EthereumRuntimeRPCApi::initialize_pending_block` to `output`,
/// and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_ethereum_runtime_rpc_api_initialize_pending_block_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the result of `EthereumRuntimeRPCApi::initialize_pending_block`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_ethereum_runtime_rpc_api_initialize_pending_block_decode(
    encoded: Slice,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode::read_unit(encoded, initialize_pending_block::decode) })
}
