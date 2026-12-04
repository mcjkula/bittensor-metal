//! The type `fp_evm.ExecutionInfoV2`.

use crate::fixed::DecodeError;
use crate::registry::evm_core::error::exit_reason::{self, ExitReason};
use crate::registry::fp_evm::used_gas::UsedGas;
use crate::registry::variants::ethereum_runtime_rpc_api_call_view_ok_weight::{self, OptionKind};
use crate::sequence::{fp_rpc_transaction_status_logs, system_extrinsic_data};

/// The decoded fields of `fp_evm.ExecutionInfoV2`.
#[derive(Debug, Clone, Copy)]
pub struct Output<'input> {
    /// The `exit_reason` field of this event.
    pub exit_reason: ExitReason<'input>,
    /// The `value` field of this event.
    pub value: system_extrinsic_data::Cursor<'input>,
    /// The `used_gas` field of this event.
    pub used_gas: UsedGas,
    /// The `weight_info` field of this event.
    pub weight_info: OptionKind,
    /// The `logs` field of this event.
    pub logs: fp_rpc_transaction_status_logs::Cursor<'input>,
}

impl<'input> Output<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (exit_reason, rest) = exit_reason::read(rest)?;
        let (value, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
        let (used_gas, rest) = UsedGas::decode(rest)?;
        let (weight_info, rest) = ethereum_runtime_rpc_api_call_view_ok_weight::read(rest)?;
        let (logs, rest) = fp_rpc_transaction_status_logs::Cursor::read_event(rest)?;
        Ok((Self { exit_reason, value, used_gas, weight_info, logs }, rest))
    }
}
