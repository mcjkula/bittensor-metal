//! The type `EthereumRuntimeRPCApi.current_all`.

use crate::fixed::DecodeError;
use crate::registry::variants::{
    ethereum_runtime_rpc_api_current_block, ethereum_runtime_rpc_api_current_receipts,
    ethereum_runtime_rpc_api_current_transaction_statuses,
};

/// The decoded fields of `EthereumRuntimeRPCApi.current_all`.
#[derive(Debug, Clone, Copy)]
pub struct EthereumRuntimeRpcApiCurrentAll<'input> {
    /// The `field_0` field of this event.
    pub field_0: ethereum_runtime_rpc_api_current_block::OptionKind<'input>,
    /// The `field_1` field of this event.
    pub field_1: ethereum_runtime_rpc_api_current_receipts::OptionKind<'input>,
    /// The `field_2` field of this event.
    pub field_2: ethereum_runtime_rpc_api_current_transaction_statuses::OptionKind<'input>,
}

impl<'input> EthereumRuntimeRpcApiCurrentAll<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = ethereum_runtime_rpc_api_current_block::read(rest)?;
        let (field_1, rest) = ethereum_runtime_rpc_api_current_receipts::read(rest)?;
        let (field_2, rest) = ethereum_runtime_rpc_api_current_transaction_statuses::read(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}
