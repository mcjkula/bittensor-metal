//! The events of the `BaseFee` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::base_fee::{self, Event};
use runtime_interface::registry::primitive_types::u256;
use runtime_interface::registry::sp_arithmetic::per_things::permill::Permill;

use crate::{decode, status};

/// The fixed C fields of the `NewBaseFeePerGas` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NewBaseFeePerGas {
    /// The `fee` field of this event.
    pub fee: u256::U256,
}

const _: () = assert!(
    size_of::<NewBaseFeePerGas>() == 32 && align_of::<NewBaseFeePerGas>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `NewElasticity` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NewElasticity {
    /// The `elasticity` field of this event.
    pub elasticity: Permill,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 28],
}

const _: () = assert!(
    size_of::<NewElasticity>() == 32 && align_of::<NewElasticity>() == 4,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `NewBaseFeePerGas` payload.
    pub new_base_fee_per_gas: NewBaseFeePerGas,
    /// The `NewElasticity` payload.
    pub new_elasticity: NewElasticity,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 32],
}

const _: () = assert!(
    size_of::<Payload>() == 32 && align_of::<Payload>() == 8,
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
    size_of::<EventRecord>() == 40
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::NewBaseFeePerGas { fee } => {
                (0, Payload { new_base_fee_per_gas: NewBaseFeePerGas { fee } })
            }
            Event::BaseFeeOverflow => (1, Payload { inactive: [0; 32] }),
            Event::NewElasticity { elasticity } => {
                (2, Payload { new_elasticity: NewElasticity { elasticity, padding: [0; 28] } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `BaseFee` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_base_fee_decode(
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
            base_fee::decode(input).map(EventRecord::from)
        })
    }
}
