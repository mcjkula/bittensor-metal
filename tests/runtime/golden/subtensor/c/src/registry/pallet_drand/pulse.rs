//! The type `pallet_drand.types.Pulse`.

use runtime_interface::registry::pallet_drand::pulse::Pulse;

use crate::sequence::Cursor;

/// The fixed C fields of the `PulseRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PulseRecord {
    /// The `round` field of this event.
    pub round: u64,
    /// The `randomness` field of this event.
    pub randomness: Cursor<16>,
    /// The `signature` field of this event.
    pub signature: Cursor<16>,
}

const _: () = assert!(
    size_of::<PulseRecord>() == if size_of::<usize>() == 4 { 48 } else { 88 }
        && align_of::<PulseRecord>() == 8,
    "the initialized payload"
);

impl From<Pulse<'_>> for PulseRecord {
    fn from(decoded: Pulse<'_>) -> Self {
        let Pulse { round, randomness, signature } = decoded;
        Self {
            round,
            randomness: Cursor::<16>::start_counted(&randomness.remaining()),
            signature: Cursor::<16>::start_counted(&signature.remaining()),
        }
    }
}
