//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_10, payloads_11};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw81` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw81 {
    /// The `value` field of this event.
    pub value: [u8; 81],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 47],
}

const _: () =
    assert!(size_of::<Raw81>() == 128 && align_of::<Raw81>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw81` variant.
pub(crate) fn publish_82(fields: &payloads_10::Raw81) -> KindRecord {
    let payloads_10::Raw81 { value } = *fields;
    KindRecord {
        kind: 82,
        padding: [0; 7],
        value: Payload { raw81: Raw81 { value, padding: [0; 47] } },
    }
}

/// The fixed C fields of the `Raw82` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw82 {
    /// The `value` field of this event.
    pub value: [u8; 82],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 46],
}

const _: () =
    assert!(size_of::<Raw82>() == 128 && align_of::<Raw82>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw82` variant.
pub(crate) fn publish_83(fields: &payloads_10::Raw82) -> KindRecord {
    let payloads_10::Raw82 { value } = *fields;
    KindRecord {
        kind: 83,
        padding: [0; 7],
        value: Payload { raw82: Raw82 { value, padding: [0; 46] } },
    }
}

/// The fixed C fields of the `Raw83` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw83 {
    /// The `value` field of this event.
    pub value: [u8; 83],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 45],
}

const _: () =
    assert!(size_of::<Raw83>() == 128 && align_of::<Raw83>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw83` variant.
pub(crate) fn publish_84(fields: &payloads_10::Raw83) -> KindRecord {
    let payloads_10::Raw83 { value } = *fields;
    KindRecord {
        kind: 84,
        padding: [0; 7],
        value: Payload { raw83: Raw83 { value, padding: [0; 45] } },
    }
}

/// The fixed C fields of the `Raw84` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw84 {
    /// The `value` field of this event.
    pub value: [u8; 84],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 44],
}

const _: () =
    assert!(size_of::<Raw84>() == 128 && align_of::<Raw84>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw84` variant.
pub(crate) fn publish_85(fields: &payloads_10::Raw84) -> KindRecord {
    let payloads_10::Raw84 { value } = *fields;
    KindRecord {
        kind: 85,
        padding: [0; 7],
        value: Payload { raw84: Raw84 { value, padding: [0; 44] } },
    }
}

/// The fixed C fields of the `Raw85` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw85 {
    /// The `value` field of this event.
    pub value: [u8; 85],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 43],
}

const _: () =
    assert!(size_of::<Raw85>() == 128 && align_of::<Raw85>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw85` variant.
pub(crate) fn publish_86(fields: &payloads_10::Raw85) -> KindRecord {
    let payloads_10::Raw85 { value } = *fields;
    KindRecord {
        kind: 86,
        padding: [0; 7],
        value: Payload { raw85: Raw85 { value, padding: [0; 43] } },
    }
}

/// The fixed C fields of the `Raw86` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw86 {
    /// The `value` field of this event.
    pub value: [u8; 86],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 42],
}

const _: () =
    assert!(size_of::<Raw86>() == 128 && align_of::<Raw86>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw86` variant.
pub(crate) fn publish_87(fields: &payloads_10::Raw86) -> KindRecord {
    let payloads_10::Raw86 { value } = *fields;
    KindRecord {
        kind: 87,
        padding: [0; 7],
        value: Payload { raw86: Raw86 { value, padding: [0; 42] } },
    }
}

/// The fixed C fields of the `Raw87` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw87 {
    /// The `value` field of this event.
    pub value: [u8; 87],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 41],
}

const _: () =
    assert!(size_of::<Raw87>() == 128 && align_of::<Raw87>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw87` variant.
pub(crate) fn publish_88(fields: &payloads_11::Raw87) -> KindRecord {
    let payloads_11::Raw87 { value } = *fields;
    KindRecord {
        kind: 88,
        padding: [0; 7],
        value: Payload { raw87: Raw87 { value, padding: [0; 41] } },
    }
}

/// The fixed C fields of the `Raw88` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw88 {
    /// The `value` field of this event.
    pub value: [u8; 88],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Raw88>() == 128 && align_of::<Raw88>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw88` variant.
pub(crate) fn publish_89(fields: &payloads_11::Raw88) -> KindRecord {
    let payloads_11::Raw88 { value } = *fields;
    KindRecord {
        kind: 89,
        padding: [0; 7],
        value: Payload { raw88: Raw88 { value, padding: [0; 40] } },
    }
}

/// The fixed C fields of the `Raw89` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw89 {
    /// The `value` field of this event.
    pub value: [u8; 89],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 39],
}

const _: () =
    assert!(size_of::<Raw89>() == 128 && align_of::<Raw89>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw89` variant.
pub(crate) fn publish_90(fields: &payloads_11::Raw89) -> KindRecord {
    let payloads_11::Raw89 { value } = *fields;
    KindRecord {
        kind: 90,
        padding: [0; 7],
        value: Payload { raw89: Raw89 { value, padding: [0; 39] } },
    }
}

/// The fixed C fields of the `Raw90` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw90 {
    /// The `value` field of this event.
    pub value: [u8; 90],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 38],
}

const _: () =
    assert!(size_of::<Raw90>() == 128 && align_of::<Raw90>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw90` variant.
pub(crate) fn publish_91(fields: &payloads_11::Raw90) -> KindRecord {
    let payloads_11::Raw90 { value } = *fields;
    KindRecord {
        kind: 91,
        padding: [0; 7],
        value: Payload { raw90: Raw90 { value, padding: [0; 38] } },
    }
}
