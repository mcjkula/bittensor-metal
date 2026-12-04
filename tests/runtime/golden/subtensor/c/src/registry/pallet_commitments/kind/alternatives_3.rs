//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_4, payloads_5};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw31` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw31 {
    /// The `value` field of this event.
    pub value: [u8; 31],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 97],
}

const _: () =
    assert!(size_of::<Raw31>() == 128 && align_of::<Raw31>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw31` variant.
pub(crate) fn publish_32(fields: &payloads_4::Raw31) -> KindRecord {
    let payloads_4::Raw31 { value } = *fields;
    KindRecord {
        kind: 32,
        padding: [0; 7],
        value: Payload { raw31: Raw31 { value, padding: [0; 97] } },
    }
}

/// The fixed C fields of the `Raw32` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw32 {
    /// The `value` field of this event.
    pub value: [u8; 32],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 96],
}

const _: () =
    assert!(size_of::<Raw32>() == 128 && align_of::<Raw32>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw32` variant.
pub(crate) fn publish_33(fields: &payloads_4::Raw32) -> KindRecord {
    let payloads_4::Raw32 { value } = *fields;
    KindRecord {
        kind: 33,
        padding: [0; 7],
        value: Payload { raw32: Raw32 { value, padding: [0; 96] } },
    }
}

/// The fixed C fields of the `Raw33` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw33 {
    /// The `value` field of this event.
    pub value: [u8; 33],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 95],
}

const _: () =
    assert!(size_of::<Raw33>() == 128 && align_of::<Raw33>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw33` variant.
pub(crate) fn publish_34(fields: &payloads_4::Raw33) -> KindRecord {
    let payloads_4::Raw33 { value } = *fields;
    KindRecord {
        kind: 34,
        padding: [0; 7],
        value: Payload { raw33: Raw33 { value, padding: [0; 95] } },
    }
}

/// The fixed C fields of the `Raw34` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw34 {
    /// The `value` field of this event.
    pub value: [u8; 34],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 94],
}

const _: () =
    assert!(size_of::<Raw34>() == 128 && align_of::<Raw34>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw34` variant.
pub(crate) fn publish_35(fields: &payloads_4::Raw34) -> KindRecord {
    let payloads_4::Raw34 { value } = *fields;
    KindRecord {
        kind: 35,
        padding: [0; 7],
        value: Payload { raw34: Raw34 { value, padding: [0; 94] } },
    }
}

/// The fixed C fields of the `Raw35` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw35 {
    /// The `value` field of this event.
    pub value: [u8; 35],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 93],
}

const _: () =
    assert!(size_of::<Raw35>() == 128 && align_of::<Raw35>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw35` variant.
pub(crate) fn publish_36(fields: &payloads_4::Raw35) -> KindRecord {
    let payloads_4::Raw35 { value } = *fields;
    KindRecord {
        kind: 36,
        padding: [0; 7],
        value: Payload { raw35: Raw35 { value, padding: [0; 93] } },
    }
}

/// The fixed C fields of the `Raw36` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw36 {
    /// The `value` field of this event.
    pub value: [u8; 36],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 92],
}

const _: () =
    assert!(size_of::<Raw36>() == 128 && align_of::<Raw36>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw36` variant.
pub(crate) fn publish_37(fields: &payloads_4::Raw36) -> KindRecord {
    let payloads_4::Raw36 { value } = *fields;
    KindRecord {
        kind: 37,
        padding: [0; 7],
        value: Payload { raw36: Raw36 { value, padding: [0; 92] } },
    }
}

/// The fixed C fields of the `Raw37` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw37 {
    /// The `value` field of this event.
    pub value: [u8; 37],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 91],
}

const _: () =
    assert!(size_of::<Raw37>() == 128 && align_of::<Raw37>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw37` variant.
pub(crate) fn publish_38(fields: &payloads_4::Raw37) -> KindRecord {
    let payloads_4::Raw37 { value } = *fields;
    KindRecord {
        kind: 38,
        padding: [0; 7],
        value: Payload { raw37: Raw37 { value, padding: [0; 91] } },
    }
}

/// The fixed C fields of the `Raw38` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw38 {
    /// The `value` field of this event.
    pub value: [u8; 38],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 90],
}

const _: () =
    assert!(size_of::<Raw38>() == 128 && align_of::<Raw38>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw38` variant.
pub(crate) fn publish_39(fields: &payloads_4::Raw38) -> KindRecord {
    let payloads_4::Raw38 { value } = *fields;
    KindRecord {
        kind: 39,
        padding: [0; 7],
        value: Payload { raw38: Raw38 { value, padding: [0; 90] } },
    }
}

/// The fixed C fields of the `Raw39` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw39 {
    /// The `value` field of this event.
    pub value: [u8; 39],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 89],
}

const _: () =
    assert!(size_of::<Raw39>() == 128 && align_of::<Raw39>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw39` variant.
pub(crate) fn publish_40(fields: &payloads_5::Raw39) -> KindRecord {
    let payloads_5::Raw39 { value } = *fields;
    KindRecord {
        kind: 40,
        padding: [0; 7],
        value: Payload { raw39: Raw39 { value, padding: [0; 89] } },
    }
}

/// The fixed C fields of the `Raw40` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw40 {
    /// The `value` field of this event.
    pub value: [u8; 40],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 88],
}

const _: () =
    assert!(size_of::<Raw40>() == 128 && align_of::<Raw40>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw40` variant.
pub(crate) fn publish_41(fields: &payloads_5::Raw40) -> KindRecord {
    let payloads_5::Raw40 { value } = *fields;
    KindRecord {
        kind: 41,
        padding: [0; 7],
        value: Payload { raw40: Raw40 { value, padding: [0; 88] } },
    }
}
