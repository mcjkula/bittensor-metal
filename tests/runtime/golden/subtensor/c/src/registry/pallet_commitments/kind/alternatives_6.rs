//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_7, payloads_8};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw61` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw61 {
    /// The `value` field of this event.
    pub value: [u8; 61],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 67],
}

const _: () =
    assert!(size_of::<Raw61>() == 128 && align_of::<Raw61>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw61` variant.
pub(crate) fn publish_62(fields: &payloads_7::Raw61) -> KindRecord {
    let payloads_7::Raw61 { value } = *fields;
    KindRecord {
        kind: 62,
        padding: [0; 7],
        value: Payload { raw61: Raw61 { value, padding: [0; 67] } },
    }
}

/// The fixed C fields of the `Raw62` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw62 {
    /// The `value` field of this event.
    pub value: [u8; 62],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 66],
}

const _: () =
    assert!(size_of::<Raw62>() == 128 && align_of::<Raw62>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw62` variant.
pub(crate) fn publish_63(fields: &payloads_7::Raw62) -> KindRecord {
    let payloads_7::Raw62 { value } = *fields;
    KindRecord {
        kind: 63,
        padding: [0; 7],
        value: Payload { raw62: Raw62 { value, padding: [0; 66] } },
    }
}

/// The fixed C fields of the `Raw63` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw63 {
    /// The `value` field of this event.
    pub value: [u8; 63],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 65],
}

const _: () =
    assert!(size_of::<Raw63>() == 128 && align_of::<Raw63>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw63` variant.
pub(crate) fn publish_64(fields: &payloads_8::Raw63) -> KindRecord {
    let payloads_8::Raw63 { value } = *fields;
    KindRecord {
        kind: 64,
        padding: [0; 7],
        value: Payload { raw63: Raw63 { value, padding: [0; 65] } },
    }
}

/// The fixed C fields of the `Raw64` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw64 {
    /// The `value` field of this event.
    pub value: [u8; 64],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 64],
}

const _: () =
    assert!(size_of::<Raw64>() == 128 && align_of::<Raw64>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw64` variant.
pub(crate) fn publish_65(fields: &payloads_8::Raw64) -> KindRecord {
    let payloads_8::Raw64 { value } = *fields;
    KindRecord {
        kind: 65,
        padding: [0; 7],
        value: Payload { raw64: Raw64 { value, padding: [0; 64] } },
    }
}

/// The fixed C fields of the `Raw65` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw65 {
    /// The `value` field of this event.
    pub value: [u8; 65],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 63],
}

const _: () =
    assert!(size_of::<Raw65>() == 128 && align_of::<Raw65>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw65` variant.
pub(crate) fn publish_66(fields: &payloads_8::Raw65) -> KindRecord {
    let payloads_8::Raw65 { value } = *fields;
    KindRecord {
        kind: 66,
        padding: [0; 7],
        value: Payload { raw65: Raw65 { value, padding: [0; 63] } },
    }
}

/// The fixed C fields of the `Raw66` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw66 {
    /// The `value` field of this event.
    pub value: [u8; 66],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 62],
}

const _: () =
    assert!(size_of::<Raw66>() == 128 && align_of::<Raw66>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw66` variant.
pub(crate) fn publish_67(fields: &payloads_8::Raw66) -> KindRecord {
    let payloads_8::Raw66 { value } = *fields;
    KindRecord {
        kind: 67,
        padding: [0; 7],
        value: Payload { raw66: Raw66 { value, padding: [0; 62] } },
    }
}

/// The fixed C fields of the `Raw67` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw67 {
    /// The `value` field of this event.
    pub value: [u8; 67],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 61],
}

const _: () =
    assert!(size_of::<Raw67>() == 128 && align_of::<Raw67>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw67` variant.
pub(crate) fn publish_68(fields: &payloads_8::Raw67) -> KindRecord {
    let payloads_8::Raw67 { value } = *fields;
    KindRecord {
        kind: 68,
        padding: [0; 7],
        value: Payload { raw67: Raw67 { value, padding: [0; 61] } },
    }
}

/// The fixed C fields of the `Raw68` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw68 {
    /// The `value` field of this event.
    pub value: [u8; 68],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () =
    assert!(size_of::<Raw68>() == 128 && align_of::<Raw68>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw68` variant.
pub(crate) fn publish_69(fields: &payloads_8::Raw68) -> KindRecord {
    let payloads_8::Raw68 { value } = *fields;
    KindRecord {
        kind: 69,
        padding: [0; 7],
        value: Payload { raw68: Raw68 { value, padding: [0; 60] } },
    }
}

/// The fixed C fields of the `Raw69` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw69 {
    /// The `value` field of this event.
    pub value: [u8; 69],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 59],
}

const _: () =
    assert!(size_of::<Raw69>() == 128 && align_of::<Raw69>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw69` variant.
pub(crate) fn publish_70(fields: &payloads_8::Raw69) -> KindRecord {
    let payloads_8::Raw69 { value } = *fields;
    KindRecord {
        kind: 70,
        padding: [0; 7],
        value: Payload { raw69: Raw69 { value, padding: [0; 59] } },
    }
}

/// The fixed C fields of the `Raw70` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw70 {
    /// The `value` field of this event.
    pub value: [u8; 70],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 58],
}

const _: () =
    assert!(size_of::<Raw70>() == 128 && align_of::<Raw70>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw70` variant.
pub(crate) fn publish_71(fields: &payloads_8::Raw70) -> KindRecord {
    let payloads_8::Raw70 { value } = *fields;
    KindRecord {
        kind: 71,
        padding: [0; 7],
        value: Payload { raw70: Raw70 { value, padding: [0; 58] } },
    }
}
