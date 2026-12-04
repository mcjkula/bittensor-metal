//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_6, payloads_7};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw51` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw51 {
    /// The `value` field of this event.
    pub value: [u8; 51],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 77],
}

const _: () =
    assert!(size_of::<Raw51>() == 128 && align_of::<Raw51>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw51` variant.
pub(crate) fn publish_52(fields: &payloads_6::Raw51) -> KindRecord {
    let payloads_6::Raw51 { value } = *fields;
    KindRecord {
        kind: 52,
        padding: [0; 7],
        value: Payload { raw51: Raw51 { value, padding: [0; 77] } },
    }
}

/// The fixed C fields of the `Raw52` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw52 {
    /// The `value` field of this event.
    pub value: [u8; 52],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 76],
}

const _: () =
    assert!(size_of::<Raw52>() == 128 && align_of::<Raw52>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw52` variant.
pub(crate) fn publish_53(fields: &payloads_6::Raw52) -> KindRecord {
    let payloads_6::Raw52 { value } = *fields;
    KindRecord {
        kind: 53,
        padding: [0; 7],
        value: Payload { raw52: Raw52 { value, padding: [0; 76] } },
    }
}

/// The fixed C fields of the `Raw53` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw53 {
    /// The `value` field of this event.
    pub value: [u8; 53],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 75],
}

const _: () =
    assert!(size_of::<Raw53>() == 128 && align_of::<Raw53>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw53` variant.
pub(crate) fn publish_54(fields: &payloads_6::Raw53) -> KindRecord {
    let payloads_6::Raw53 { value } = *fields;
    KindRecord {
        kind: 54,
        padding: [0; 7],
        value: Payload { raw53: Raw53 { value, padding: [0; 75] } },
    }
}

/// The fixed C fields of the `Raw54` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw54 {
    /// The `value` field of this event.
    pub value: [u8; 54],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 74],
}

const _: () =
    assert!(size_of::<Raw54>() == 128 && align_of::<Raw54>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw54` variant.
pub(crate) fn publish_55(fields: &payloads_6::Raw54) -> KindRecord {
    let payloads_6::Raw54 { value } = *fields;
    KindRecord {
        kind: 55,
        padding: [0; 7],
        value: Payload { raw54: Raw54 { value, padding: [0; 74] } },
    }
}

/// The fixed C fields of the `Raw55` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw55 {
    /// The `value` field of this event.
    pub value: [u8; 55],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 73],
}

const _: () =
    assert!(size_of::<Raw55>() == 128 && align_of::<Raw55>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw55` variant.
pub(crate) fn publish_56(fields: &payloads_7::Raw55) -> KindRecord {
    let payloads_7::Raw55 { value } = *fields;
    KindRecord {
        kind: 56,
        padding: [0; 7],
        value: Payload { raw55: Raw55 { value, padding: [0; 73] } },
    }
}

/// The fixed C fields of the `Raw56` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw56 {
    /// The `value` field of this event.
    pub value: [u8; 56],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 72],
}

const _: () =
    assert!(size_of::<Raw56>() == 128 && align_of::<Raw56>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw56` variant.
pub(crate) fn publish_57(fields: &payloads_7::Raw56) -> KindRecord {
    let payloads_7::Raw56 { value } = *fields;
    KindRecord {
        kind: 57,
        padding: [0; 7],
        value: Payload { raw56: Raw56 { value, padding: [0; 72] } },
    }
}

/// The fixed C fields of the `Raw57` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw57 {
    /// The `value` field of this event.
    pub value: [u8; 57],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 71],
}

const _: () =
    assert!(size_of::<Raw57>() == 128 && align_of::<Raw57>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw57` variant.
pub(crate) fn publish_58(fields: &payloads_7::Raw57) -> KindRecord {
    let payloads_7::Raw57 { value } = *fields;
    KindRecord {
        kind: 58,
        padding: [0; 7],
        value: Payload { raw57: Raw57 { value, padding: [0; 71] } },
    }
}

/// The fixed C fields of the `Raw58` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw58 {
    /// The `value` field of this event.
    pub value: [u8; 58],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 70],
}

const _: () =
    assert!(size_of::<Raw58>() == 128 && align_of::<Raw58>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw58` variant.
pub(crate) fn publish_59(fields: &payloads_7::Raw58) -> KindRecord {
    let payloads_7::Raw58 { value } = *fields;
    KindRecord {
        kind: 59,
        padding: [0; 7],
        value: Payload { raw58: Raw58 { value, padding: [0; 70] } },
    }
}

/// The fixed C fields of the `Raw59` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw59 {
    /// The `value` field of this event.
    pub value: [u8; 59],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 69],
}

const _: () =
    assert!(size_of::<Raw59>() == 128 && align_of::<Raw59>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw59` variant.
pub(crate) fn publish_60(fields: &payloads_7::Raw59) -> KindRecord {
    let payloads_7::Raw59 { value } = *fields;
    KindRecord {
        kind: 60,
        padding: [0; 7],
        value: Payload { raw59: Raw59 { value, padding: [0; 69] } },
    }
}

/// The fixed C fields of the `Raw60` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw60 {
    /// The `value` field of this event.
    pub value: [u8; 60],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 68],
}

const _: () =
    assert!(size_of::<Raw60>() == 128 && align_of::<Raw60>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw60` variant.
pub(crate) fn publish_61(fields: &payloads_7::Raw60) -> KindRecord {
    let payloads_7::Raw60 { value } = *fields;
    KindRecord {
        kind: 61,
        padding: [0; 7],
        value: Payload { raw60: Raw60 { value, padding: [0; 68] } },
    }
}
