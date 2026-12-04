//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_5, payloads_6};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw41` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw41 {
    /// The `value` field of this event.
    pub value: [u8; 41],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 87],
}

const _: () =
    assert!(size_of::<Raw41>() == 128 && align_of::<Raw41>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw41` variant.
pub(crate) fn publish_42(fields: &payloads_5::Raw41) -> KindRecord {
    let payloads_5::Raw41 { value } = *fields;
    KindRecord {
        kind: 42,
        padding: [0; 7],
        value: Payload { raw41: Raw41 { value, padding: [0; 87] } },
    }
}

/// The fixed C fields of the `Raw42` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw42 {
    /// The `value` field of this event.
    pub value: [u8; 42],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 86],
}

const _: () =
    assert!(size_of::<Raw42>() == 128 && align_of::<Raw42>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw42` variant.
pub(crate) fn publish_43(fields: &payloads_5::Raw42) -> KindRecord {
    let payloads_5::Raw42 { value } = *fields;
    KindRecord {
        kind: 43,
        padding: [0; 7],
        value: Payload { raw42: Raw42 { value, padding: [0; 86] } },
    }
}

/// The fixed C fields of the `Raw43` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw43 {
    /// The `value` field of this event.
    pub value: [u8; 43],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 85],
}

const _: () =
    assert!(size_of::<Raw43>() == 128 && align_of::<Raw43>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw43` variant.
pub(crate) fn publish_44(fields: &payloads_5::Raw43) -> KindRecord {
    let payloads_5::Raw43 { value } = *fields;
    KindRecord {
        kind: 44,
        padding: [0; 7],
        value: Payload { raw43: Raw43 { value, padding: [0; 85] } },
    }
}

/// The fixed C fields of the `Raw44` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw44 {
    /// The `value` field of this event.
    pub value: [u8; 44],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 84],
}

const _: () =
    assert!(size_of::<Raw44>() == 128 && align_of::<Raw44>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw44` variant.
pub(crate) fn publish_45(fields: &payloads_5::Raw44) -> KindRecord {
    let payloads_5::Raw44 { value } = *fields;
    KindRecord {
        kind: 45,
        padding: [0; 7],
        value: Payload { raw44: Raw44 { value, padding: [0; 84] } },
    }
}

/// The fixed C fields of the `Raw45` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw45 {
    /// The `value` field of this event.
    pub value: [u8; 45],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 83],
}

const _: () =
    assert!(size_of::<Raw45>() == 128 && align_of::<Raw45>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw45` variant.
pub(crate) fn publish_46(fields: &payloads_5::Raw45) -> KindRecord {
    let payloads_5::Raw45 { value } = *fields;
    KindRecord {
        kind: 46,
        padding: [0; 7],
        value: Payload { raw45: Raw45 { value, padding: [0; 83] } },
    }
}

/// The fixed C fields of the `Raw46` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw46 {
    /// The `value` field of this event.
    pub value: [u8; 46],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 82],
}

const _: () =
    assert!(size_of::<Raw46>() == 128 && align_of::<Raw46>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw46` variant.
pub(crate) fn publish_47(fields: &payloads_5::Raw46) -> KindRecord {
    let payloads_5::Raw46 { value } = *fields;
    KindRecord {
        kind: 47,
        padding: [0; 7],
        value: Payload { raw46: Raw46 { value, padding: [0; 82] } },
    }
}

/// The fixed C fields of the `Raw47` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw47 {
    /// The `value` field of this event.
    pub value: [u8; 47],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 81],
}

const _: () =
    assert!(size_of::<Raw47>() == 128 && align_of::<Raw47>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw47` variant.
pub(crate) fn publish_48(fields: &payloads_6::Raw47) -> KindRecord {
    let payloads_6::Raw47 { value } = *fields;
    KindRecord {
        kind: 48,
        padding: [0; 7],
        value: Payload { raw47: Raw47 { value, padding: [0; 81] } },
    }
}

/// The fixed C fields of the `Raw48` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw48 {
    /// The `value` field of this event.
    pub value: [u8; 48],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 80],
}

const _: () =
    assert!(size_of::<Raw48>() == 128 && align_of::<Raw48>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw48` variant.
pub(crate) fn publish_49(fields: &payloads_6::Raw48) -> KindRecord {
    let payloads_6::Raw48 { value } = *fields;
    KindRecord {
        kind: 49,
        padding: [0; 7],
        value: Payload { raw48: Raw48 { value, padding: [0; 80] } },
    }
}

/// The fixed C fields of the `Raw49` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw49 {
    /// The `value` field of this event.
    pub value: [u8; 49],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 79],
}

const _: () =
    assert!(size_of::<Raw49>() == 128 && align_of::<Raw49>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw49` variant.
pub(crate) fn publish_50(fields: &payloads_6::Raw49) -> KindRecord {
    let payloads_6::Raw49 { value } = *fields;
    KindRecord {
        kind: 50,
        padding: [0; 7],
        value: Payload { raw49: Raw49 { value, padding: [0; 79] } },
    }
}

/// The fixed C fields of the `Raw50` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw50 {
    /// The `value` field of this event.
    pub value: [u8; 50],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 78],
}

const _: () =
    assert!(size_of::<Raw50>() == 128 && align_of::<Raw50>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw50` variant.
pub(crate) fn publish_51(fields: &payloads_6::Raw50) -> KindRecord {
    let payloads_6::Raw50 { value } = *fields;
    KindRecord {
        kind: 51,
        padding: [0; 7],
        value: Payload { raw50: Raw50 { value, padding: [0; 78] } },
    }
}
