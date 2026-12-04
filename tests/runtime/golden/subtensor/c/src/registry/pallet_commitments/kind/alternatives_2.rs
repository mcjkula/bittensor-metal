//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_2, payloads_3};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw21` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw21 {
    /// The `value` field of this event.
    pub value: [u8; 21],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 107],
}

const _: () =
    assert!(size_of::<Raw21>() == 128 && align_of::<Raw21>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw21` variant.
pub(crate) fn publish_22(fields: &payloads_2::Raw21) -> KindRecord {
    let payloads_2::Raw21 { value } = *fields;
    KindRecord {
        kind: 22,
        padding: [0; 7],
        value: Payload { raw21: Raw21 { value, padding: [0; 107] } },
    }
}

/// The fixed C fields of the `Raw22` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw22 {
    /// The `value` field of this event.
    pub value: [u8; 22],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 106],
}

const _: () =
    assert!(size_of::<Raw22>() == 128 && align_of::<Raw22>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw22` variant.
pub(crate) fn publish_23(fields: &payloads_2::Raw22) -> KindRecord {
    let payloads_2::Raw22 { value } = *fields;
    KindRecord {
        kind: 23,
        padding: [0; 7],
        value: Payload { raw22: Raw22 { value, padding: [0; 106] } },
    }
}

/// The fixed C fields of the `Raw23` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw23 {
    /// The `value` field of this event.
    pub value: [u8; 23],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 105],
}

const _: () =
    assert!(size_of::<Raw23>() == 128 && align_of::<Raw23>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw23` variant.
pub(crate) fn publish_24(fields: &payloads_3::Raw23) -> KindRecord {
    let payloads_3::Raw23 { value } = *fields;
    KindRecord {
        kind: 24,
        padding: [0; 7],
        value: Payload { raw23: Raw23 { value, padding: [0; 105] } },
    }
}

/// The fixed C fields of the `Raw24` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw24 {
    /// The `value` field of this event.
    pub value: [u8; 24],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 104],
}

const _: () =
    assert!(size_of::<Raw24>() == 128 && align_of::<Raw24>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw24` variant.
pub(crate) fn publish_25(fields: &payloads_3::Raw24) -> KindRecord {
    let payloads_3::Raw24 { value } = *fields;
    KindRecord {
        kind: 25,
        padding: [0; 7],
        value: Payload { raw24: Raw24 { value, padding: [0; 104] } },
    }
}

/// The fixed C fields of the `Raw25` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw25 {
    /// The `value` field of this event.
    pub value: [u8; 25],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 103],
}

const _: () =
    assert!(size_of::<Raw25>() == 128 && align_of::<Raw25>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw25` variant.
pub(crate) fn publish_26(fields: &payloads_3::Raw25) -> KindRecord {
    let payloads_3::Raw25 { value } = *fields;
    KindRecord {
        kind: 26,
        padding: [0; 7],
        value: Payload { raw25: Raw25 { value, padding: [0; 103] } },
    }
}

/// The fixed C fields of the `Raw26` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw26 {
    /// The `value` field of this event.
    pub value: [u8; 26],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 102],
}

const _: () =
    assert!(size_of::<Raw26>() == 128 && align_of::<Raw26>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw26` variant.
pub(crate) fn publish_27(fields: &payloads_3::Raw26) -> KindRecord {
    let payloads_3::Raw26 { value } = *fields;
    KindRecord {
        kind: 27,
        padding: [0; 7],
        value: Payload { raw26: Raw26 { value, padding: [0; 102] } },
    }
}

/// The fixed C fields of the `Raw27` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw27 {
    /// The `value` field of this event.
    pub value: [u8; 27],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 101],
}

const _: () =
    assert!(size_of::<Raw27>() == 128 && align_of::<Raw27>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw27` variant.
pub(crate) fn publish_28(fields: &payloads_3::Raw27) -> KindRecord {
    let payloads_3::Raw27 { value } = *fields;
    KindRecord {
        kind: 28,
        padding: [0; 7],
        value: Payload { raw27: Raw27 { value, padding: [0; 101] } },
    }
}

/// The fixed C fields of the `Raw28` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw28 {
    /// The `value` field of this event.
    pub value: [u8; 28],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 100],
}

const _: () =
    assert!(size_of::<Raw28>() == 128 && align_of::<Raw28>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw28` variant.
pub(crate) fn publish_29(fields: &payloads_3::Raw28) -> KindRecord {
    let payloads_3::Raw28 { value } = *fields;
    KindRecord {
        kind: 29,
        padding: [0; 7],
        value: Payload { raw28: Raw28 { value, padding: [0; 100] } },
    }
}

/// The fixed C fields of the `Raw29` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw29 {
    /// The `value` field of this event.
    pub value: [u8; 29],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 99],
}

const _: () =
    assert!(size_of::<Raw29>() == 128 && align_of::<Raw29>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw29` variant.
pub(crate) fn publish_30(fields: &payloads_3::Raw29) -> KindRecord {
    let payloads_3::Raw29 { value } = *fields;
    KindRecord {
        kind: 30,
        padding: [0; 7],
        value: Payload { raw29: Raw29 { value, padding: [0; 99] } },
    }
}

/// The fixed C fields of the `Raw30` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw30 {
    /// The `value` field of this event.
    pub value: [u8; 30],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 98],
}

const _: () =
    assert!(size_of::<Raw30>() == 128 && align_of::<Raw30>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw30` variant.
pub(crate) fn publish_31(fields: &payloads_3::Raw30) -> KindRecord {
    let payloads_3::Raw30 { value } = *fields;
    KindRecord {
        kind: 31,
        padding: [0; 7],
        value: Payload { raw30: Raw30 { value, padding: [0; 98] } },
    }
}
