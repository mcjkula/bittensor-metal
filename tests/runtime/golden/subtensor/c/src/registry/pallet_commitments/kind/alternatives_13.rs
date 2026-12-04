//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_16, payloads_17};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};
use crate::sequence::Cursor;

/// The fixed C fields of the `Keccak256` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Keccak256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 96],
}

const _: () = assert!(
    size_of::<Keccak256>() == 128 && align_of::<Keccak256>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `Keccak256` variant.
pub(crate) fn publish_132(fields: &payloads_16::Keccak256) -> KindRecord {
    let payloads_16::Keccak256 { value } = *fields;
    KindRecord {
        kind: 132,
        padding: [0; 7],
        value: Payload { keccak256: Keccak256 { value, padding: [0; 96] } },
    }
}

/// The fixed C fields of the `ShaThree256` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ShaThree256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 96],
}

const _: () = assert!(
    size_of::<ShaThree256>() == 128 && align_of::<ShaThree256>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ShaThree256` variant.
pub(crate) fn publish_133(fields: &payloads_16::ShaThree256) -> KindRecord {
    let payloads_16::ShaThree256 { value } = *fields;
    KindRecord {
        kind: 133,
        padding: [0; 7],
        value: Payload { sha_three256: ShaThree256 { value, padding: [0; 96] } },
    }
}

/// The fixed C fields of the `TimelockEncrypted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TimelockEncrypted {
    /// The `encrypted` field of this event.
    pub encrypted: Cursor<16>,
    /// The initialized bytes before `reveal_round`.
    pub padding_reveal_round: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `reveal_round` field of this event.
    pub reveal_round: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 96 } else { 80 }],
}

const _: () = assert!(
    size_of::<TimelockEncrypted>() == 128 && align_of::<TimelockEncrypted>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TimelockEncrypted` variant.
pub(crate) fn publish_134(fields: &payloads_16::TimelockEncrypted<'_>) -> KindRecord {
    let payloads_16::TimelockEncrypted { encrypted, reveal_round } = *fields;
    KindRecord {
        kind: 134,
        padding: [0; 7],
        value: Payload {
            timelock_encrypted: TimelockEncrypted {
                encrypted: Cursor::<16>::start_counted(&encrypted.remaining()),
                padding_reveal_round: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
                reveal_round,
                padding: [0; if size_of::<usize>() == 4 { 96 } else { 80 }],
            },
        },
    }
}

/// The fixed C fields of the `BigRaw` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BigRaw {
    /// The `value` field of this event.
    pub value: Cursor<16>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 108 } else { 88 }],
}

const _: () = assert!(
    size_of::<BigRaw>() == 128
        && align_of::<BigRaw>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `BigRaw` variant.
pub(crate) fn publish_136(fields: &payloads_17::BigRaw<'_>) -> KindRecord {
    let payloads_17::BigRaw { value } = *fields;
    KindRecord {
        kind: 136,
        padding: [0; 7],
        value: Payload {
            big_raw: BigRaw {
                value: Cursor::<16>::start_counted(&value.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 108 } else { 88 }],
            },
        },
    }
}

/// The fixed C fields of the `TimelockRevealFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TimelockRevealFailed {
    /// The `encrypted` field of this event.
    pub encrypted: Cursor<16>,
    /// The initialized bytes before `reveal_round`.
    pub padding_reveal_round: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `reveal_round` field of this event.
    pub reveal_round: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 96 } else { 80 }],
}

const _: () = assert!(
    size_of::<TimelockRevealFailed>() == 128 && align_of::<TimelockRevealFailed>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TimelockRevealFailed` variant.
pub(crate) fn publish_137(fields: &payloads_17::TimelockRevealFailed<'_>) -> KindRecord {
    let payloads_17::TimelockRevealFailed { encrypted, reveal_round } = *fields;
    KindRecord {
        kind: 137,
        padding: [0; 7],
        value: Payload {
            timelock_reveal_failed: TimelockRevealFailed {
                encrypted: Cursor::<16>::start_counted(&encrypted.remaining()),
                padding_reveal_round: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
                reveal_round,
                padding: [0; if size_of::<usize>() == 4 { 96 } else { 80 }],
            },
        },
    }
}
