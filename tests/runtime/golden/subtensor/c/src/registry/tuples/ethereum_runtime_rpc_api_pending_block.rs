//! The type `EthereumRuntimeRPCApi.pending_block`.

use runtime_interface::registry::tuples::ethereum_runtime_rpc_api_pending_block::EthereumRuntimeRpcApiPendingBlock;

use crate::registry::variants::{
    ethereum_runtime_rpc_api_current_block, ethereum_runtime_rpc_api_current_transaction_statuses,
};

/// The fixed C fields of the `EthereumRuntimeRpcApiPendingBlockRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EthereumRuntimeRpcApiPendingBlockRecord {
    /// The `field_0` field of this event.
    pub field_0: ethereum_runtime_rpc_api_current_block::OptionKindRecord,
    /// The `field_1` field of this event.
    pub field_1: ethereum_runtime_rpc_api_current_transaction_statuses::OptionKindRecord,
}

const _: () = assert!(
    size_of::<EthereumRuntimeRpcApiPendingBlockRecord>()
        == if size_of::<usize>() == 4 { 712 } else { 792 }
        && align_of::<EthereumRuntimeRpcApiPendingBlockRecord>() == 8,
    "the initialized payload"
);

impl From<EthereumRuntimeRpcApiPendingBlock<'_>> for EthereumRuntimeRpcApiPendingBlockRecord {
    fn from(decoded: EthereumRuntimeRpcApiPendingBlock<'_>) -> Self {
        let EthereumRuntimeRpcApiPendingBlock { field_0, field_1 } = decoded;
        Self {
            field_0: ethereum_runtime_rpc_api_current_block::OptionKindRecord::from(field_0),
            field_1: ethereum_runtime_rpc_api_current_transaction_statuses::OptionKindRecord::from(
                field_1,
            ),
        }
    }
}
