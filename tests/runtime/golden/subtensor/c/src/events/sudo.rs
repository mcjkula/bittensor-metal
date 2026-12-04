//! The events of the `Sudo` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::sudo::{self, Event};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKindRecord;
use crate::{decode, status};

/// The fixed C fields of the `Sudid` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Sudid {
    /// The `sudo_result` field of this event.
    pub sudo_result: ResultKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 58],
}

const _: () =
    assert!(size_of::<Sudid>() == 65 && align_of::<Sudid>() == 1, "the initialized payload");

/// The fixed C fields of the `KeyChanged` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct KeyChanged {
    /// The `old` field of this event.
    pub old: OptionalAccountId32,
    /// The `new` field of this event.
    pub new: AccountId32,
}

const _: () = assert!(
    size_of::<KeyChanged>() == 65 && align_of::<KeyChanged>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `SudoAsDone` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SudoAsDone {
    /// The `sudo_result` field of this event.
    pub sudo_result: ResultKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 58],
}

const _: () = assert!(
    size_of::<SudoAsDone>() == 65 && align_of::<SudoAsDone>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Sudid` payload.
    pub sudid: Sudid,
    /// The `KeyChanged` payload.
    pub key_changed: KeyChanged,
    /// The `SudoAsDone` payload.
    pub sudo_as_done: SudoAsDone,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 65],
}

const _: () = assert!(
    size_of::<Payload>() == 65 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 66
        && align_of::<EventRecord>() == 1
        && core::mem::offset_of!(EventRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::Sudid { sudo_result } => (
                0,
                Payload {
                    sudid: Sudid {
                        sudo_result: ResultKindRecord::from(sudo_result),
                        padding: [0; 58],
                    },
                },
            ),
            Event::KeyChanged { old, new } => (
                1,
                Payload { key_changed: KeyChanged { old: OptionalAccountId32::from(old), new } },
            ),
            Event::KeyRemoved => (2, Payload { inactive: [0; 65] }),
            Event::SudoAsDone { sudo_result } => (
                3,
                Payload {
                    sudo_as_done: SudoAsDone {
                        sudo_result: ResultKindRecord::from(sudo_result),
                        padding: [0; 58],
                    },
                },
            ),
        };
        Self { kind, value }
    }
}

/// Decodes the complete SCALE event of the `Sudo` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_sudo_decode(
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
            sudo::decode(input).map(EventRecord::from)
        })
    }
}
