//! The events of the `Contracts` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::contracts::{self, Event};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::registry::pallet_contracts::origin::OriginRecord;
use crate::sequence::Cursor;
use crate::{decode, status};

/// The fixed C fields of the `Instantiated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Instantiated {
    /// The `deployer` field of this event.
    pub deployer: AccountId32,
    /// The `contract` field of this event.
    pub contract: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<Instantiated>() == 96 && align_of::<Instantiated>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Terminated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Terminated {
    /// The `contract` field of this event.
    pub contract: AccountId32,
    /// The `beneficiary` field of this event.
    pub beneficiary: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<Terminated>() == 96 && align_of::<Terminated>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `CodeStored` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CodeStored {
    /// The `code_hash` field of this event.
    pub code_hash: h256::H256,
    /// The `deposit_held` field of this event.
    pub deposit_held: TaoBalance,
    /// The `uploader` field of this event.
    pub uploader: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () = assert!(
    size_of::<CodeStored>() == 96 && align_of::<CodeStored>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `ContractEmitted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ContractEmitted {
    /// The `contract` field of this event.
    pub contract: AccountId32,
    /// The `data` field of this event.
    pub data: Cursor<16>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 44 } else { 24 }],
}

const _: () = assert!(
    size_of::<ContractEmitted>() == 96
        && align_of::<ContractEmitted>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `CodeRemoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CodeRemoved {
    /// The `code_hash` field of this event.
    pub code_hash: h256::H256,
    /// The `deposit_released` field of this event.
    pub deposit_released: TaoBalance,
    /// The `remover` field of this event.
    pub remover: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () = assert!(
    size_of::<CodeRemoved>() == 96 && align_of::<CodeRemoved>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `ContractCodeUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ContractCodeUpdated {
    /// The `contract` field of this event.
    pub contract: AccountId32,
    /// The `new_code_hash` field of this event.
    pub new_code_hash: h256::H256,
    /// The `old_code_hash` field of this event.
    pub old_code_hash: h256::H256,
}

const _: () = assert!(
    size_of::<ContractCodeUpdated>() == 96 && align_of::<ContractCodeUpdated>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Called` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Called {
    /// The `caller` field of this event.
    pub caller: OriginRecord,
    /// The `contract` field of this event.
    pub contract: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 31],
}

const _: () =
    assert!(size_of::<Called>() == 96 && align_of::<Called>() == 1, "the initialized payload");

/// The fixed C fields of the `DelegateCalled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DelegateCalled {
    /// The `contract` field of this event.
    pub contract: AccountId32,
    /// The `code_hash` field of this event.
    pub code_hash: h256::H256,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<DelegateCalled>() == 96 && align_of::<DelegateCalled>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `StorageDepositTransferredAndHeld` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StorageDepositTransferredAndHeld {
    /// The `from` field of this event.
    pub from: AccountId32,
    /// The `to` field of this event.
    pub to: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () = assert!(
    size_of::<StorageDepositTransferredAndHeld>() == 96
        && align_of::<StorageDepositTransferredAndHeld>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `StorageDepositTransferredAndReleased` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StorageDepositTransferredAndReleased {
    /// The `from` field of this event.
    pub from: AccountId32,
    /// The `to` field of this event.
    pub to: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () = assert!(
    size_of::<StorageDepositTransferredAndReleased>() == 96
        && align_of::<StorageDepositTransferredAndReleased>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Instantiated` payload.
    pub instantiated: Instantiated,
    /// The `Terminated` payload.
    pub terminated: Terminated,
    /// The `CodeStored` payload.
    pub code_stored: CodeStored,
    /// The `ContractEmitted` payload.
    pub contract_emitted: ContractEmitted,
    /// The `CodeRemoved` payload.
    pub code_removed: CodeRemoved,
    /// The `ContractCodeUpdated` payload.
    pub contract_code_updated: ContractCodeUpdated,
    /// The `Called` payload.
    pub called: Called,
    /// The `DelegateCalled` payload.
    pub delegate_called: DelegateCalled,
    /// The `StorageDepositTransferredAndHeld` payload.
    pub storage_deposit_transferred_and_held: StorageDepositTransferredAndHeld,
    /// The `StorageDepositTransferredAndReleased` payload.
    pub storage_deposit_transferred_and_released: StorageDepositTransferredAndReleased,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 96],
}

const _: () = assert!(
    size_of::<Payload>() == 96 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 104
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event<'_>> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::contracts::Event variant"
    )]
    fn from(event: Event<'_>) -> Self {
        let (kind, value) = match event {
            Event::Instantiated { deployer, contract } => {
                (0, Payload { instantiated: Instantiated { deployer, contract, padding: [0; 32] } })
            }
            Event::Terminated { contract, beneficiary } => {
                (1, Payload { terminated: Terminated { contract, beneficiary, padding: [0; 32] } })
            }
            Event::CodeStored { code_hash, deposit_held, uploader } => (
                2,
                Payload {
                    code_stored: CodeStored { code_hash, deposit_held, uploader, padding: [0; 24] },
                },
            ),
            Event::ContractEmitted { contract, data } => (
                3,
                Payload {
                    contract_emitted: ContractEmitted {
                        contract,
                        data: Cursor::<16>::start_counted(&data.remaining()),
                        padding: [0; if size_of::<usize>() == 4 { 44 } else { 24 }],
                    },
                },
            ),
            Event::CodeRemoved { code_hash, deposit_released, remover } => (
                4,
                Payload {
                    code_removed: CodeRemoved {
                        code_hash,
                        deposit_released,
                        remover,
                        padding: [0; 24],
                    },
                },
            ),
            Event::ContractCodeUpdated { contract, new_code_hash, old_code_hash } => (
                5,
                Payload {
                    contract_code_updated: ContractCodeUpdated {
                        contract,
                        new_code_hash,
                        old_code_hash,
                    },
                },
            ),
            Event::Called { caller, contract } => (
                6,
                Payload {
                    called: Called {
                        caller: OriginRecord::from(caller),
                        contract,
                        padding: [0; 31],
                    },
                },
            ),
            Event::DelegateCalled { contract, code_hash } => (
                7,
                Payload {
                    delegate_called: DelegateCalled { contract, code_hash, padding: [0; 32] },
                },
            ),
            Event::StorageDepositTransferredAndHeld { from, to, amount } => (
                8,
                Payload {
                    storage_deposit_transferred_and_held: StorageDepositTransferredAndHeld {
                        from,
                        to,
                        amount,
                        padding: [0; 24],
                    },
                },
            ),
            Event::StorageDepositTransferredAndReleased { from, to, amount } => (
                9,
                Payload {
                    storage_deposit_transferred_and_released:
                        StorageDepositTransferredAndReleased { from, to, amount, padding: [0; 24] },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `Contracts` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_contracts_decode(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the event.
///
/// # Safety
///
/// The caller lends the input and writable event.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable event.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            contracts::decode(input).map(EventRecord::from)
        })
    }
}
