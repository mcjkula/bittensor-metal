//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_14, payloads_15};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw111` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw111 {
    /// The `value` field of this event.
    pub value: [u8; 111],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 17],
}

const _: () =
    assert!(size_of::<Raw111>() == 128 && align_of::<Raw111>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw111` variant.
pub(crate) fn publish_112(fields: &payloads_14::Raw111) -> KindRecord {
    let payloads_14::Raw111 { value } = *fields;
    KindRecord {
        kind: 112,
        padding: [0; 7],
        value: Payload { raw111: Raw111 { value, padding: [0; 17] } },
    }
}

/// The fixed C fields of the `Raw112` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw112 {
    /// The `value` field of this event.
    pub value: [u8; 112],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 16],
}

const _: () =
    assert!(size_of::<Raw112>() == 128 && align_of::<Raw112>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw112` variant.
pub(crate) fn publish_113(fields: &payloads_14::Raw112) -> KindRecord {
    let payloads_14::Raw112 { value } = *fields;
    KindRecord {
        kind: 113,
        padding: [0; 7],
        value: Payload { raw112: Raw112 { value, padding: [0; 16] } },
    }
}

/// The fixed C fields of the `Raw113` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw113 {
    /// The `value` field of this event.
    pub value: [u8; 113],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 15],
}

const _: () =
    assert!(size_of::<Raw113>() == 128 && align_of::<Raw113>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw113` variant.
pub(crate) fn publish_114(fields: &payloads_14::Raw113) -> KindRecord {
    let payloads_14::Raw113 { value } = *fields;
    KindRecord {
        kind: 114,
        padding: [0; 7],
        value: Payload { raw113: Raw113 { value, padding: [0; 15] } },
    }
}

/// The fixed C fields of the `Raw114` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw114 {
    /// The `value` field of this event.
    pub value: [u8; 114],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 14],
}

const _: () =
    assert!(size_of::<Raw114>() == 128 && align_of::<Raw114>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw114` variant.
pub(crate) fn publish_115(fields: &payloads_14::Raw114) -> KindRecord {
    let payloads_14::Raw114 { value } = *fields;
    KindRecord {
        kind: 115,
        padding: [0; 7],
        value: Payload { raw114: Raw114 { value, padding: [0; 14] } },
    }
}

/// The fixed C fields of the `Raw115` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw115 {
    /// The `value` field of this event.
    pub value: [u8; 115],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 13],
}

const _: () =
    assert!(size_of::<Raw115>() == 128 && align_of::<Raw115>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw115` variant.
pub(crate) fn publish_116(fields: &payloads_14::Raw115) -> KindRecord {
    let payloads_14::Raw115 { value } = *fields;
    KindRecord {
        kind: 116,
        padding: [0; 7],
        value: Payload { raw115: Raw115 { value, padding: [0; 13] } },
    }
}

/// The fixed C fields of the `Raw116` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw116 {
    /// The `value` field of this event.
    pub value: [u8; 116],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 12],
}

const _: () =
    assert!(size_of::<Raw116>() == 128 && align_of::<Raw116>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw116` variant.
pub(crate) fn publish_117(fields: &payloads_14::Raw116) -> KindRecord {
    let payloads_14::Raw116 { value } = *fields;
    KindRecord {
        kind: 117,
        padding: [0; 7],
        value: Payload { raw116: Raw116 { value, padding: [0; 12] } },
    }
}

/// The fixed C fields of the `Raw117` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw117 {
    /// The `value` field of this event.
    pub value: [u8; 117],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 11],
}

const _: () =
    assert!(size_of::<Raw117>() == 128 && align_of::<Raw117>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw117` variant.
pub(crate) fn publish_118(fields: &payloads_14::Raw117) -> KindRecord {
    let payloads_14::Raw117 { value } = *fields;
    KindRecord {
        kind: 118,
        padding: [0; 7],
        value: Payload { raw117: Raw117 { value, padding: [0; 11] } },
    }
}

/// The fixed C fields of the `Raw118` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw118 {
    /// The `value` field of this event.
    pub value: [u8; 118],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 10],
}

const _: () =
    assert!(size_of::<Raw118>() == 128 && align_of::<Raw118>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw118` variant.
pub(crate) fn publish_119(fields: &payloads_14::Raw118) -> KindRecord {
    let payloads_14::Raw118 { value } = *fields;
    KindRecord {
        kind: 119,
        padding: [0; 7],
        value: Payload { raw118: Raw118 { value, padding: [0; 10] } },
    }
}

/// The fixed C fields of the `Raw119` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw119 {
    /// The `value` field of this event.
    pub value: [u8; 119],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 9],
}

const _: () =
    assert!(size_of::<Raw119>() == 128 && align_of::<Raw119>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw119` variant.
pub(crate) fn publish_120(fields: &payloads_15::Raw119) -> KindRecord {
    let payloads_15::Raw119 { value } = *fields;
    KindRecord {
        kind: 120,
        padding: [0; 7],
        value: Payload { raw119: Raw119 { value, padding: [0; 9] } },
    }
}

/// The fixed C fields of the `Raw120` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw120 {
    /// The `value` field of this event.
    pub value: [u8; 120],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () =
    assert!(size_of::<Raw120>() == 128 && align_of::<Raw120>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw120` variant.
pub(crate) fn publish_121(fields: &payloads_15::Raw120) -> KindRecord {
    let payloads_15::Raw120 { value } = *fields;
    KindRecord {
        kind: 121,
        padding: [0; 7],
        value: Payload { raw120: Raw120 { value, padding: [0; 8] } },
    }
}
