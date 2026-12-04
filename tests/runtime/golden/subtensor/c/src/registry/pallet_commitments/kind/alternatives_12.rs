//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_15, payloads_16};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw121` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw121 {
    /// The `value` field of this event.
    pub value: [u8; 121],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () =
    assert!(size_of::<Raw121>() == 128 && align_of::<Raw121>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw121` variant.
pub(crate) fn publish_122(fields: &payloads_15::Raw121) -> KindRecord {
    let payloads_15::Raw121 { value } = *fields;
    KindRecord {
        kind: 122,
        padding: [0; 7],
        value: Payload { raw121: Raw121 { value, padding: [0; 7] } },
    }
}

/// The fixed C fields of the `Raw122` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw122 {
    /// The `value` field of this event.
    pub value: [u8; 122],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 6],
}

const _: () =
    assert!(size_of::<Raw122>() == 128 && align_of::<Raw122>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw122` variant.
pub(crate) fn publish_123(fields: &payloads_15::Raw122) -> KindRecord {
    let payloads_15::Raw122 { value } = *fields;
    KindRecord {
        kind: 123,
        padding: [0; 7],
        value: Payload { raw122: Raw122 { value, padding: [0; 6] } },
    }
}

/// The fixed C fields of the `Raw123` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw123 {
    /// The `value` field of this event.
    pub value: [u8; 123],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 5],
}

const _: () =
    assert!(size_of::<Raw123>() == 128 && align_of::<Raw123>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw123` variant.
pub(crate) fn publish_124(fields: &payloads_15::Raw123) -> KindRecord {
    let payloads_15::Raw123 { value } = *fields;
    KindRecord {
        kind: 124,
        padding: [0; 7],
        value: Payload { raw123: Raw123 { value, padding: [0; 5] } },
    }
}

/// The fixed C fields of the `Raw124` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw124 {
    /// The `value` field of this event.
    pub value: [u8; 124],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () =
    assert!(size_of::<Raw124>() == 128 && align_of::<Raw124>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw124` variant.
pub(crate) fn publish_125(fields: &payloads_15::Raw124) -> KindRecord {
    let payloads_15::Raw124 { value } = *fields;
    KindRecord {
        kind: 125,
        padding: [0; 7],
        value: Payload { raw124: Raw124 { value, padding: [0; 4] } },
    }
}

/// The fixed C fields of the `Raw125` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw125 {
    /// The `value` field of this event.
    pub value: [u8; 125],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 3],
}

const _: () =
    assert!(size_of::<Raw125>() == 128 && align_of::<Raw125>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw125` variant.
pub(crate) fn publish_126(fields: &payloads_15::Raw125) -> KindRecord {
    let payloads_15::Raw125 { value } = *fields;
    KindRecord {
        kind: 126,
        padding: [0; 7],
        value: Payload { raw125: Raw125 { value, padding: [0; 3] } },
    }
}

/// The fixed C fields of the `Raw126` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw126 {
    /// The `value` field of this event.
    pub value: [u8; 126],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 2],
}

const _: () =
    assert!(size_of::<Raw126>() == 128 && align_of::<Raw126>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw126` variant.
pub(crate) fn publish_127(fields: &payloads_15::Raw126) -> KindRecord {
    let payloads_15::Raw126 { value } = *fields;
    KindRecord {
        kind: 127,
        padding: [0; 7],
        value: Payload { raw126: Raw126 { value, padding: [0; 2] } },
    }
}

/// The fixed C fields of the `Raw127` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw127 {
    /// The `value` field of this event.
    pub value: [u8; 127],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 1],
}

const _: () =
    assert!(size_of::<Raw127>() == 128 && align_of::<Raw127>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw127` variant.
pub(crate) fn publish_128(fields: &payloads_16::Raw127) -> KindRecord {
    let payloads_16::Raw127 { value } = *fields;
    KindRecord {
        kind: 128,
        padding: [0; 7],
        value: Payload { raw127: Raw127 { value, padding: [0; 1] } },
    }
}

/// The fixed C fields of the `Raw128` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw128 {
    /// The `value` field of this event.
    pub value: [u8; 128],
}

const _: () =
    assert!(size_of::<Raw128>() == 128 && align_of::<Raw128>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw128` variant.
pub(crate) fn publish_129(fields: &payloads_16::Raw128) -> KindRecord {
    let payloads_16::Raw128 { value } = *fields;
    KindRecord { kind: 129, padding: [0; 7], value: Payload { raw128: Raw128 { value } } }
}

/// The fixed C fields of the `BlakeTwo256` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BlakeTwo256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 96],
}

const _: () = assert!(
    size_of::<BlakeTwo256>() == 128 && align_of::<BlakeTwo256>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BlakeTwo256` variant.
pub(crate) fn publish_130(fields: &payloads_16::BlakeTwo256) -> KindRecord {
    let payloads_16::BlakeTwo256 { value } = *fields;
    KindRecord {
        kind: 130,
        padding: [0; 7],
        value: Payload { blake_two256: BlakeTwo256 { value, padding: [0; 96] } },
    }
}

/// The fixed C fields of the `Sha256` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Sha256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 96],
}

const _: () =
    assert!(size_of::<Sha256>() == 128 && align_of::<Sha256>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Sha256` variant.
pub(crate) fn publish_131(fields: &payloads_16::Sha256) -> KindRecord {
    let payloads_16::Sha256 { value } = *fields;
    KindRecord {
        kind: 131,
        padding: [0; 7],
        value: Payload { sha256: Sha256 { value, padding: [0; 96] } },
    }
}
