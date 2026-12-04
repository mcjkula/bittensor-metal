//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_12, payloads_13};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw101` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw101 {
    /// The `value` field of this event.
    pub value: [u8; 101],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 27],
}

const _: () =
    assert!(size_of::<Raw101>() == 128 && align_of::<Raw101>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw101` variant.
pub(crate) fn publish_102(fields: &payloads_12::Raw101) -> KindRecord {
    let payloads_12::Raw101 { value } = *fields;
    KindRecord {
        kind: 102,
        padding: [0; 7],
        value: Payload { raw101: Raw101 { value, padding: [0; 27] } },
    }
}

/// The fixed C fields of the `Raw102` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw102 {
    /// The `value` field of this event.
    pub value: [u8; 102],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 26],
}

const _: () =
    assert!(size_of::<Raw102>() == 128 && align_of::<Raw102>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw102` variant.
pub(crate) fn publish_103(fields: &payloads_12::Raw102) -> KindRecord {
    let payloads_12::Raw102 { value } = *fields;
    KindRecord {
        kind: 103,
        padding: [0; 7],
        value: Payload { raw102: Raw102 { value, padding: [0; 26] } },
    }
}

/// The fixed C fields of the `Raw103` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw103 {
    /// The `value` field of this event.
    pub value: [u8; 103],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 25],
}

const _: () =
    assert!(size_of::<Raw103>() == 128 && align_of::<Raw103>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw103` variant.
pub(crate) fn publish_104(fields: &payloads_13::Raw103) -> KindRecord {
    let payloads_13::Raw103 { value } = *fields;
    KindRecord {
        kind: 104,
        padding: [0; 7],
        value: Payload { raw103: Raw103 { value, padding: [0; 25] } },
    }
}

/// The fixed C fields of the `Raw104` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw104 {
    /// The `value` field of this event.
    pub value: [u8; 104],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () =
    assert!(size_of::<Raw104>() == 128 && align_of::<Raw104>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw104` variant.
pub(crate) fn publish_105(fields: &payloads_13::Raw104) -> KindRecord {
    let payloads_13::Raw104 { value } = *fields;
    KindRecord {
        kind: 105,
        padding: [0; 7],
        value: Payload { raw104: Raw104 { value, padding: [0; 24] } },
    }
}

/// The fixed C fields of the `Raw105` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw105 {
    /// The `value` field of this event.
    pub value: [u8; 105],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 23],
}

const _: () =
    assert!(size_of::<Raw105>() == 128 && align_of::<Raw105>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw105` variant.
pub(crate) fn publish_106(fields: &payloads_13::Raw105) -> KindRecord {
    let payloads_13::Raw105 { value } = *fields;
    KindRecord {
        kind: 106,
        padding: [0; 7],
        value: Payload { raw105: Raw105 { value, padding: [0; 23] } },
    }
}

/// The fixed C fields of the `Raw106` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw106 {
    /// The `value` field of this event.
    pub value: [u8; 106],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 22],
}

const _: () =
    assert!(size_of::<Raw106>() == 128 && align_of::<Raw106>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw106` variant.
pub(crate) fn publish_107(fields: &payloads_13::Raw106) -> KindRecord {
    let payloads_13::Raw106 { value } = *fields;
    KindRecord {
        kind: 107,
        padding: [0; 7],
        value: Payload { raw106: Raw106 { value, padding: [0; 22] } },
    }
}

/// The fixed C fields of the `Raw107` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw107 {
    /// The `value` field of this event.
    pub value: [u8; 107],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 21],
}

const _: () =
    assert!(size_of::<Raw107>() == 128 && align_of::<Raw107>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw107` variant.
pub(crate) fn publish_108(fields: &payloads_13::Raw107) -> KindRecord {
    let payloads_13::Raw107 { value } = *fields;
    KindRecord {
        kind: 108,
        padding: [0; 7],
        value: Payload { raw107: Raw107 { value, padding: [0; 21] } },
    }
}

/// The fixed C fields of the `Raw108` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw108 {
    /// The `value` field of this event.
    pub value: [u8; 108],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 20],
}

const _: () =
    assert!(size_of::<Raw108>() == 128 && align_of::<Raw108>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw108` variant.
pub(crate) fn publish_109(fields: &payloads_13::Raw108) -> KindRecord {
    let payloads_13::Raw108 { value } = *fields;
    KindRecord {
        kind: 109,
        padding: [0; 7],
        value: Payload { raw108: Raw108 { value, padding: [0; 20] } },
    }
}

/// The fixed C fields of the `Raw109` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw109 {
    /// The `value` field of this event.
    pub value: [u8; 109],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 19],
}

const _: () =
    assert!(size_of::<Raw109>() == 128 && align_of::<Raw109>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw109` variant.
pub(crate) fn publish_110(fields: &payloads_13::Raw109) -> KindRecord {
    let payloads_13::Raw109 { value } = *fields;
    KindRecord {
        kind: 110,
        padding: [0; 7],
        value: Payload { raw109: Raw109 { value, padding: [0; 19] } },
    }
}

/// The fixed C fields of the `Raw110` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw110 {
    /// The `value` field of this event.
    pub value: [u8; 110],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 18],
}

const _: () =
    assert!(size_of::<Raw110>() == 128 && align_of::<Raw110>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw110` variant.
pub(crate) fn publish_111(fields: &payloads_13::Raw110) -> KindRecord {
    let payloads_13::Raw110 { value } = *fields;
    KindRecord {
        kind: 111,
        padding: [0; 7],
        value: Payload { raw110: Raw110 { value, padding: [0; 18] } },
    }
}
