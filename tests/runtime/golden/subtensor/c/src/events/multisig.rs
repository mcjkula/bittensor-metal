//! The events of the `Multisig` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::multisig::{self, Event};
use runtime_interface::registry::pallet_multisig::timepoint::Timepoint;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKindRecord;
use crate::{decode, status};

/// The fixed C fields of the `NewMultisig` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NewMultisig {
    /// The `approving` field of this event.
    pub approving: AccountId32,
    /// The `multisig` field of this event.
    pub multisig: AccountId32,
    /// The `call_hash` field of this event.
    pub call_hash: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 16],
}

const _: () = assert!(
    size_of::<NewMultisig>() == 112 && align_of::<NewMultisig>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `MultisigApproval` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MultisigApproval {
    /// The `approving` field of this event.
    pub approving: AccountId32,
    /// The `timepoint` field of this event.
    pub timepoint: Timepoint,
    /// The `multisig` field of this event.
    pub multisig: AccountId32,
    /// The `call_hash` field of this event.
    pub call_hash: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () = assert!(
    size_of::<MultisigApproval>() == 112 && align_of::<MultisigApproval>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `MultisigExecuted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MultisigExecuted {
    /// The `approving` field of this event.
    pub approving: AccountId32,
    /// The `timepoint` field of this event.
    pub timepoint: Timepoint,
    /// The `multisig` field of this event.
    pub multisig: AccountId32,
    /// The `call_hash` field of this event.
    pub call_hash: [u8; 32],
    /// The `result` field of this event.
    pub result: ResultKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 1],
}

const _: () = assert!(
    size_of::<MultisigExecuted>() == 112 && align_of::<MultisigExecuted>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `MultisigCancelled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MultisigCancelled {
    /// The `cancelling` field of this event.
    pub cancelling: AccountId32,
    /// The `timepoint` field of this event.
    pub timepoint: Timepoint,
    /// The `multisig` field of this event.
    pub multisig: AccountId32,
    /// The `call_hash` field of this event.
    pub call_hash: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () = assert!(
    size_of::<MultisigCancelled>() == 112 && align_of::<MultisigCancelled>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `DepositPoked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DepositPoked {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `call_hash` field of this event.
    pub call_hash: [u8; 32],
    /// The `old_deposit` field of this event.
    pub old_deposit: TaoBalance,
    /// The `new_deposit` field of this event.
    pub new_deposit: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<DepositPoked>() == 112 && align_of::<DepositPoked>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `NewMultisig` payload.
    pub new_multisig: NewMultisig,
    /// The `MultisigApproval` payload.
    pub multisig_approval: MultisigApproval,
    /// The `MultisigExecuted` payload.
    pub multisig_executed: MultisigExecuted,
    /// The `MultisigCancelled` payload.
    pub multisig_cancelled: MultisigCancelled,
    /// The `DepositPoked` payload.
    pub deposit_poked: DepositPoked,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 112],
}

const _: () = assert!(
    size_of::<Payload>() == 112 && align_of::<Payload>() == 8,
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
    size_of::<EventRecord>() == 120
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::NewMultisig { approving, multisig, call_hash } => (
                0,
                Payload {
                    new_multisig: NewMultisig { approving, multisig, call_hash, padding: [0; 16] },
                },
            ),
            Event::MultisigApproval { approving, timepoint, multisig, call_hash } => (
                1,
                Payload {
                    multisig_approval: MultisigApproval {
                        approving,
                        timepoint,
                        multisig,
                        call_hash,
                        padding: [0; 8],
                    },
                },
            ),
            Event::MultisigExecuted { approving, timepoint, multisig, call_hash, result } => (
                2,
                Payload {
                    multisig_executed: MultisigExecuted {
                        approving,
                        timepoint,
                        multisig,
                        call_hash,
                        result: ResultKindRecord::from(result),
                        padding: [0; 1],
                    },
                },
            ),
            Event::MultisigCancelled { cancelling, timepoint, multisig, call_hash } => (
                3,
                Payload {
                    multisig_cancelled: MultisigCancelled {
                        cancelling,
                        timepoint,
                        multisig,
                        call_hash,
                        padding: [0; 8],
                    },
                },
            ),
            Event::DepositPoked { who, call_hash, old_deposit, new_deposit } => (
                4,
                Payload {
                    deposit_poked: DepositPoked {
                        who,
                        call_hash,
                        old_deposit,
                        new_deposit,
                        padding: [0; 32],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `Multisig` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_multisig_decode(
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
            multisig::decode(input).map(EventRecord::from)
        })
    }
}
