//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_11, payloads_12};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw91` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw91 {
    /// The `value` field of this event.
    pub value: [u8; 91],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 37],
}

const _: () =
    assert!(size_of::<Raw91>() == 128 && align_of::<Raw91>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw91` variant.
pub(crate) fn publish_92(fields: &payloads_11::Raw91) -> KindRecord {
    let payloads_11::Raw91 { value } = *fields;
    KindRecord {
        kind: 92,
        padding: [0; 7],
        value: Payload { raw91: Raw91 { value, padding: [0; 37] } },
    }
}

/// The fixed C fields of the `Raw92` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw92 {
    /// The `value` field of this event.
    pub value: [u8; 92],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 36],
}

const _: () =
    assert!(size_of::<Raw92>() == 128 && align_of::<Raw92>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw92` variant.
pub(crate) fn publish_93(fields: &payloads_11::Raw92) -> KindRecord {
    let payloads_11::Raw92 { value } = *fields;
    KindRecord {
        kind: 93,
        padding: [0; 7],
        value: Payload { raw92: Raw92 { value, padding: [0; 36] } },
    }
}

/// The fixed C fields of the `Raw93` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw93 {
    /// The `value` field of this event.
    pub value: [u8; 93],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 35],
}

const _: () =
    assert!(size_of::<Raw93>() == 128 && align_of::<Raw93>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw93` variant.
pub(crate) fn publish_94(fields: &payloads_11::Raw93) -> KindRecord {
    let payloads_11::Raw93 { value } = *fields;
    KindRecord {
        kind: 94,
        padding: [0; 7],
        value: Payload { raw93: Raw93 { value, padding: [0; 35] } },
    }
}

/// The fixed C fields of the `Raw94` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw94 {
    /// The `value` field of this event.
    pub value: [u8; 94],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 34],
}

const _: () =
    assert!(size_of::<Raw94>() == 128 && align_of::<Raw94>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw94` variant.
pub(crate) fn publish_95(fields: &payloads_11::Raw94) -> KindRecord {
    let payloads_11::Raw94 { value } = *fields;
    KindRecord {
        kind: 95,
        padding: [0; 7],
        value: Payload { raw94: Raw94 { value, padding: [0; 34] } },
    }
}

/// The fixed C fields of the `Raw95` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw95 {
    /// The `value` field of this event.
    pub value: [u8; 95],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 33],
}

const _: () =
    assert!(size_of::<Raw95>() == 128 && align_of::<Raw95>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw95` variant.
pub(crate) fn publish_96(fields: &payloads_12::Raw95) -> KindRecord {
    let payloads_12::Raw95 { value } = *fields;
    KindRecord {
        kind: 96,
        padding: [0; 7],
        value: Payload { raw95: Raw95 { value, padding: [0; 33] } },
    }
}

/// The fixed C fields of the `Raw96` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw96 {
    /// The `value` field of this event.
    pub value: [u8; 96],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () =
    assert!(size_of::<Raw96>() == 128 && align_of::<Raw96>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw96` variant.
pub(crate) fn publish_97(fields: &payloads_12::Raw96) -> KindRecord {
    let payloads_12::Raw96 { value } = *fields;
    KindRecord {
        kind: 97,
        padding: [0; 7],
        value: Payload { raw96: Raw96 { value, padding: [0; 32] } },
    }
}

/// The fixed C fields of the `Raw97` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw97 {
    /// The `value` field of this event.
    pub value: [u8; 97],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 31],
}

const _: () =
    assert!(size_of::<Raw97>() == 128 && align_of::<Raw97>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw97` variant.
pub(crate) fn publish_98(fields: &payloads_12::Raw97) -> KindRecord {
    let payloads_12::Raw97 { value } = *fields;
    KindRecord {
        kind: 98,
        padding: [0; 7],
        value: Payload { raw97: Raw97 { value, padding: [0; 31] } },
    }
}

/// The fixed C fields of the `Raw98` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw98 {
    /// The `value` field of this event.
    pub value: [u8; 98],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 30],
}

const _: () =
    assert!(size_of::<Raw98>() == 128 && align_of::<Raw98>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw98` variant.
pub(crate) fn publish_99(fields: &payloads_12::Raw98) -> KindRecord {
    let payloads_12::Raw98 { value } = *fields;
    KindRecord {
        kind: 99,
        padding: [0; 7],
        value: Payload { raw98: Raw98 { value, padding: [0; 30] } },
    }
}

/// The fixed C fields of the `Raw99` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw99 {
    /// The `value` field of this event.
    pub value: [u8; 99],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 29],
}

const _: () =
    assert!(size_of::<Raw99>() == 128 && align_of::<Raw99>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw99` variant.
pub(crate) fn publish_100(fields: &payloads_12::Raw99) -> KindRecord {
    let payloads_12::Raw99 { value } = *fields;
    KindRecord {
        kind: 100,
        padding: [0; 7],
        value: Payload { raw99: Raw99 { value, padding: [0; 29] } },
    }
}

/// The fixed C fields of the `Raw100` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw100 {
    /// The `value` field of this event.
    pub value: [u8; 100],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 28],
}

const _: () =
    assert!(size_of::<Raw100>() == 128 && align_of::<Raw100>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw100` variant.
pub(crate) fn publish_101(fields: &payloads_12::Raw100) -> KindRecord {
    let payloads_12::Raw100 { value } = *fields;
    KindRecord {
        kind: 101,
        padding: [0; 7],
        value: Payload { raw100: Raw100 { value, padding: [0; 28] } },
    }
}
