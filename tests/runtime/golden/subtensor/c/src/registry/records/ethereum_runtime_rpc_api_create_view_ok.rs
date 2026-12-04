//! The type `fp_evm.ExecutionInfoV2`.

use runtime_interface::registry::fp_evm::used_gas::UsedGas;
use runtime_interface::registry::primitive_types::h160;
use runtime_interface::registry::records::ethereum_runtime_rpc_api_create_view_ok::Output;

use crate::registry::evm_core::error::exit_reason::ExitReasonRecord;
use crate::registry::variants::ethereum_runtime_rpc_api_call_view_ok_weight::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `OutputRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OutputRecord {
    /// The `exit_reason` field of this event.
    pub exit_reason: ExitReasonRecord,
    /// The `value` field of this event.
    pub value: h160::H160,
    /// The initialized bytes before `used_gas`.
    pub padding_used_gas: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The `used_gas` field of this event.
    pub used_gas: UsedGas,
    /// The `weight_info` field of this event.
    pub weight_info: OptionKindRecord,
    /// The `logs` field of this event.
    pub logs: Cursor<570>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<OutputRecord>() == if size_of::<usize>() == 4 { 200 } else { 240 }
        && align_of::<OutputRecord>() == 8,
    "the initialized payload"
);

impl From<Output<'_>> for OutputRecord {
    fn from(decoded: Output<'_>) -> Self {
        let Output { exit_reason, value, used_gas, weight_info, logs } = decoded;
        Self {
            exit_reason: ExitReasonRecord::from(exit_reason),
            value,
            padding_used_gas: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            used_gas,
            weight_info: OptionKindRecord::from(weight_info),
            logs: Cursor::<570>::start_counted(&logs.remaining()),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
