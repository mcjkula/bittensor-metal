//! The type `EthereumRuntimeRPCApi.pending_block`.

use crate::fixed::DecodeError;
use crate::registry::variants::{
    ethereum_runtime_rpc_api_current_block, ethereum_runtime_rpc_api_current_transaction_statuses,
};

/// The decoded fields of `EthereumRuntimeRPCApi.pending_block`.
#[derive(Debug, Clone, Copy)]
pub struct EthereumRuntimeRpcApiPendingBlock<'input> {
    /// The `field_0` field of this event.
    pub field_0: ethereum_runtime_rpc_api_current_block::OptionKind<'input>,
    /// The `field_1` field of this event.
    pub field_1: ethereum_runtime_rpc_api_current_transaction_statuses::OptionKind<'input>,
}

impl<'input> EthereumRuntimeRpcApiPendingBlock<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = ethereum_runtime_rpc_api_current_block::read(rest)?;
        let (field_1, rest) = ethereum_runtime_rpc_api_current_transaction_statuses::read(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
