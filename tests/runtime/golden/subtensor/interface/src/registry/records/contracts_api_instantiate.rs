//! The type `pallet_contracts.primitives.ContractResult`.

use crate::fixed::DecodeError;
use crate::registry::pallet_contracts::primitives::storage_deposit::{self, StorageDeposit};
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::registry::variants::contracts_api_call_events::{self, OptionKind};
use crate::registry::variants::contracts_api_instantiate_result::{self, ResultKind};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_contracts.primitives.ContractResult`.
#[derive(Debug, Clone, Copy)]
pub struct ContractResult<'input> {
    /// The `gas_consumed` field of this event.
    pub gas_consumed: Weight,
    /// The `gas_required` field of this event.
    pub gas_required: Weight,
    /// The `storage_deposit` field of this event.
    pub storage_deposit: StorageDeposit,
    /// The `debug_message` field of this event.
    pub debug_message: Cursor<'input>,
    /// The `result` field of this event.
    pub result: ResultKind<'input>,
    /// The `events` field of this event.
    pub events: OptionKind<'input>,
}

impl<'input> ContractResult<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (gas_consumed, rest) = Weight::read(rest)?;
        let (gas_required, rest) = Weight::read(rest)?;
        let (storage_deposit, rest) = storage_deposit::read(rest)?;
        let (debug_message, rest) = Cursor::read_event(rest)?;
        let (result, rest) = contracts_api_instantiate_result::read(rest)?;
        let (events, rest) = contracts_api_call_events::read(rest)?;
        Ok((
            Self { gas_consumed, gas_required, storage_deposit, debug_message, result, events },
            rest,
        ))
    }
}
