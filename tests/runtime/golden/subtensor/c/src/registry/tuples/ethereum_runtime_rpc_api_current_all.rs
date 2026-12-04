//! The type `EthereumRuntimeRPCApi.current_all`.

use runtime_interface::registry::tuples::ethereum_runtime_rpc_api_current_all::EthereumRuntimeRpcApiCurrentAll;

use crate::registry::variants::{
    ethereum_runtime_rpc_api_current_block, ethereum_runtime_rpc_api_current_receipts,
    ethereum_runtime_rpc_api_current_transaction_statuses,
};

/// The fixed C fields of the `EthereumRuntimeRpcApiCurrentAllRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EthereumRuntimeRpcApiCurrentAllRecord {
    /// The `field_0` field of this event.
    pub field_0: ethereum_runtime_rpc_api_current_block::OptionKindRecord,
    /// The `field_1` field of this event.
    pub field_1: ethereum_runtime_rpc_api_current_receipts::OptionKindRecord,
    /// The `field_2` field of this event.
    pub field_2: ethereum_runtime_rpc_api_current_transaction_statuses::OptionKindRecord,
}

const _: () = assert!(
    size_of::<EthereumRuntimeRpcApiCurrentAllRecord>()
        == if size_of::<usize>() == 4 { 736 } else { 840 }
        && align_of::<EthereumRuntimeRpcApiCurrentAllRecord>() == 8,
    "the initialized payload"
);

impl From<EthereumRuntimeRpcApiCurrentAll<'_>> for EthereumRuntimeRpcApiCurrentAllRecord {
    fn from(decoded: EthereumRuntimeRpcApiCurrentAll<'_>) -> Self {
        let EthereumRuntimeRpcApiCurrentAll { field_0, field_1, field_2 } = decoded;
        Self {
            field_0: ethereum_runtime_rpc_api_current_block::OptionKindRecord::from(field_0),
            field_1: ethereum_runtime_rpc_api_current_receipts::OptionKindRecord::from(field_1),
            field_2: ethereum_runtime_rpc_api_current_transaction_statuses::OptionKindRecord::from(
                field_2,
            ),
        }
    }
}
