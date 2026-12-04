//! The events of the `System` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::system::{self, Event};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::registry::frame_system::dispatch_event::DispatchEventRecord;
use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;
use crate::{decode, status};

/// The fixed C fields of the `ExtrinsicSuccess` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExtrinsicSuccess {
    /// The `dispatch_info` field of this event.
    pub dispatch_info: DispatchEventRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<ExtrinsicSuccess>() == 64 && align_of::<ExtrinsicSuccess>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExtrinsicFailed {
    /// The `dispatch_error` field of this event.
    pub dispatch_error: DispatchErrorRecord,
    /// The initialized bytes before `dispatch_info`.
    pub padding_dispatch_info: [u8; 2],
    /// The `dispatch_info` field of this event.
    pub dispatch_info: DispatchEventRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<ExtrinsicFailed>() == 64 && align_of::<ExtrinsicFailed>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `NewAccount` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NewAccount {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<NewAccount>() == 64 && align_of::<NewAccount>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `KilledAccount` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct KilledAccount {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<KilledAccount>() == 64 && align_of::<KilledAccount>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Remarked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Remarked {
    /// The `sender` field of this event.
    pub sender: AccountId32,
    /// The `hash` field of this event.
    pub hash: h256::H256,
}

const _: () =
    assert!(size_of::<Remarked>() == 64 && align_of::<Remarked>() == 1, "the initialized payload");

/// The fixed C fields of the `UpgradeAuthorized` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct UpgradeAuthorized {
    /// The `code_hash` field of this event.
    pub code_hash: h256::H256,
    /// The `check_version` field of this event.
    pub check_version: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 31],
}

const _: () = assert!(
    size_of::<UpgradeAuthorized>() == 64 && align_of::<UpgradeAuthorized>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `RejectedInvalidAuthorizedUpgrade` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RejectedInvalidAuthorizedUpgrade {
    /// The `code_hash` field of this event.
    pub code_hash: h256::H256,
    /// The `error` field of this event.
    pub error: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 26],
}

const _: () = assert!(
    size_of::<RejectedInvalidAuthorizedUpgrade>() == 64
        && align_of::<RejectedInvalidAuthorizedUpgrade>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `ExtrinsicSuccess` payload.
    pub extrinsic_success: ExtrinsicSuccess,
    /// The `ExtrinsicFailed` payload.
    pub extrinsic_failed: ExtrinsicFailed,
    /// The `NewAccount` payload.
    pub new_account: NewAccount,
    /// The `KilledAccount` payload.
    pub killed_account: KilledAccount,
    /// The `Remarked` payload.
    pub remarked: Remarked,
    /// The `UpgradeAuthorized` payload.
    pub upgrade_authorized: UpgradeAuthorized,
    /// The `RejectedInvalidAuthorizedUpgrade` payload.
    pub rejected_invalid_authorized_upgrade: RejectedInvalidAuthorizedUpgrade,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 64],
}

const _: () = assert!(
    size_of::<Payload>() == 64 && align_of::<Payload>() == 8,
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
    size_of::<EventRecord>() == 72
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::ExtrinsicSuccess { dispatch_info } => (
                0,
                Payload {
                    extrinsic_success: ExtrinsicSuccess {
                        dispatch_info: DispatchEventRecord::from(dispatch_info),
                        padding: [0; 40],
                    },
                },
            ),
            Event::ExtrinsicFailed { dispatch_error, dispatch_info } => (
                1,
                Payload {
                    extrinsic_failed: ExtrinsicFailed {
                        dispatch_error: DispatchErrorRecord::from(dispatch_error),
                        padding_dispatch_info: [0; 2],
                        dispatch_info: DispatchEventRecord::from(dispatch_info),
                        padding: [0; 32],
                    },
                },
            ),
            Event::CodeUpdated => (2, Payload { inactive: [0; 64] }),
            Event::NewAccount { account } => {
                (3, Payload { new_account: NewAccount { account, padding: [0; 32] } })
            }
            Event::KilledAccount { account } => {
                (4, Payload { killed_account: KilledAccount { account, padding: [0; 32] } })
            }
            Event::Remarked { sender, hash } => {
                (5, Payload { remarked: Remarked { sender, hash } })
            }
            Event::UpgradeAuthorized { code_hash, check_version } => (
                6,
                Payload {
                    upgrade_authorized: UpgradeAuthorized {
                        code_hash,
                        check_version,
                        padding: [0; 31],
                    },
                },
            ),
            Event::RejectedInvalidAuthorizedUpgrade { code_hash, error } => (
                7,
                Payload {
                    rejected_invalid_authorized_upgrade: RejectedInvalidAuthorizedUpgrade {
                        code_hash,
                        error: DispatchErrorRecord::from(error),
                        padding: [0; 26],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `System` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_system_decode(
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
            system::decode(input).map(EventRecord::from)
        })
    }
}
