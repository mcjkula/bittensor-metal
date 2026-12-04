//! The type `pallet_contracts.primitives.ContractResult`.

use runtime_interface::registry::records::contracts_api_instantiate::ContractResult;

use crate::registry::pallet_contracts::primitives::storage_deposit::StorageDepositRecord;
use crate::registry::variants::contracts_api_call_events::OptionKindRecord;
use crate::registry::variants::contracts_api_instantiate_result::ResultKindRecord;
use crate::results::sp_weights_weight_v2_weight_fields::Weight;
use crate::sequence::Cursor;

/// The fixed C fields of the `ContractResultRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ContractResultRecord {
    /// The `gas_consumed` field of this event.
    pub gas_consumed: Weight,
    /// The `gas_required` field of this event.
    pub gas_required: Weight,
    /// The `storage_deposit` field of this event.
    pub storage_deposit: StorageDepositRecord,
    /// The `debug_message` field of this event.
    pub debug_message: Cursor<16>,
    /// The `result` field of this event.
    pub result: ResultKindRecord,
    /// The `events` field of this event.
    pub events: OptionKindRecord,
}

const _: () = assert!(
    size_of::<ContractResultRecord>() == if size_of::<usize>() == 4 { 152 } else { 224 }
        && align_of::<ContractResultRecord>() == 8,
    "the initialized payload"
);

impl From<ContractResult<'_>> for ContractResultRecord {
    fn from(decoded: ContractResult<'_>) -> Self {
        let ContractResult {
            gas_consumed,
            gas_required,
            storage_deposit,
            debug_message,
            result,
            events,
        } = decoded;
        Self {
            gas_consumed: Weight::from(gas_consumed),
            gas_required: Weight::from(gas_required),
            storage_deposit: StorageDepositRecord::from(storage_deposit),
            debug_message: Cursor::<16>::start_counted(&debug_message.remaining()),
            result: ResultKindRecord::from(result),
            events: OptionKindRecord::from(events),
        }
    }
}
