//! The events of the `Ethereum` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::ethereum::{self, Event};
use runtime_interface::registry::primitive_types::{h160, h256};

use crate::registry::evm_core::error::exit_reason::ExitReasonRecord;
use crate::sequence::Cursor;
use crate::{decode, status};

/// The fixed C fields of the `Executed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Executed {
    /// The `from` field of this event.
    pub from: h160::H160,
    /// The `to` field of this event.
    pub to: h160::H160,
    /// The `transaction_hash` field of this event.
    pub transaction_hash: h256::H256,
    /// The `exit_reason` field of this event.
    pub exit_reason: ExitReasonRecord,
    /// The `extra_data` field of this event.
    pub extra_data: Cursor<16>,
}

const _: () = assert!(
    size_of::<Executed>() == if size_of::<usize>() == 4 { 112 } else { 152 }
        && align_of::<Executed>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Executed` payload.
    pub executed: Executed,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 112 } else { 152 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 112 } else { 152 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == if size_of::<usize>() == 4 { 116 } else { 160 }
        && align_of::<EventRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(EventRecord, value) == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<Event<'_>> for EventRecord {
    fn from(event: Event<'_>) -> Self {
        let (kind, value) = match event {
            Event::Executed { from, to, transaction_hash, exit_reason, extra_data } => (
                0,
                Payload {
                    executed: Executed {
                        from,
                        to,
                        transaction_hash,
                        exit_reason: ExitReasonRecord::from(exit_reason),
                        extra_data: Cursor::<16>::start_counted(&extra_data.remaining()),
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}

/// Decodes the complete SCALE event of the `Ethereum` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_ethereum_decode(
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
            ethereum::decode(input).map(EventRecord::from)
        })
    }
}
