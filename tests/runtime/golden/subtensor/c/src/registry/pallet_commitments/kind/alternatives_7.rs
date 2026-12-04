//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_9, payloads_10};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw71` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw71 {
    /// The `value` field of this event.
    pub value: [u8; 71],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 57],
}

const _: () =
    assert!(size_of::<Raw71>() == 128 && align_of::<Raw71>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw71` variant.
pub(crate) fn publish_72(fields: &payloads_9::Raw71) -> KindRecord {
    let payloads_9::Raw71 { value } = *fields;
    KindRecord {
        kind: 72,
        padding: [0; 7],
        value: Payload { raw71: Raw71 { value, padding: [0; 57] } },
    }
}

/// The fixed C fields of the `Raw72` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw72 {
    /// The `value` field of this event.
    pub value: [u8; 72],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 56],
}

const _: () =
    assert!(size_of::<Raw72>() == 128 && align_of::<Raw72>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw72` variant.
pub(crate) fn publish_73(fields: &payloads_9::Raw72) -> KindRecord {
    let payloads_9::Raw72 { value } = *fields;
    KindRecord {
        kind: 73,
        padding: [0; 7],
        value: Payload { raw72: Raw72 { value, padding: [0; 56] } },
    }
}

/// The fixed C fields of the `Raw73` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw73 {
    /// The `value` field of this event.
    pub value: [u8; 73],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 55],
}

const _: () =
    assert!(size_of::<Raw73>() == 128 && align_of::<Raw73>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw73` variant.
pub(crate) fn publish_74(fields: &payloads_9::Raw73) -> KindRecord {
    let payloads_9::Raw73 { value } = *fields;
    KindRecord {
        kind: 74,
        padding: [0; 7],
        value: Payload { raw73: Raw73 { value, padding: [0; 55] } },
    }
}

/// The fixed C fields of the `Raw74` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw74 {
    /// The `value` field of this event.
    pub value: [u8; 74],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 54],
}

const _: () =
    assert!(size_of::<Raw74>() == 128 && align_of::<Raw74>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw74` variant.
pub(crate) fn publish_75(fields: &payloads_9::Raw74) -> KindRecord {
    let payloads_9::Raw74 { value } = *fields;
    KindRecord {
        kind: 75,
        padding: [0; 7],
        value: Payload { raw74: Raw74 { value, padding: [0; 54] } },
    }
}

/// The fixed C fields of the `Raw75` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw75 {
    /// The `value` field of this event.
    pub value: [u8; 75],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 53],
}

const _: () =
    assert!(size_of::<Raw75>() == 128 && align_of::<Raw75>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw75` variant.
pub(crate) fn publish_76(fields: &payloads_9::Raw75) -> KindRecord {
    let payloads_9::Raw75 { value } = *fields;
    KindRecord {
        kind: 76,
        padding: [0; 7],
        value: Payload { raw75: Raw75 { value, padding: [0; 53] } },
    }
}

/// The fixed C fields of the `Raw76` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw76 {
    /// The `value` field of this event.
    pub value: [u8; 76],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 52],
}

const _: () =
    assert!(size_of::<Raw76>() == 128 && align_of::<Raw76>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw76` variant.
pub(crate) fn publish_77(fields: &payloads_9::Raw76) -> KindRecord {
    let payloads_9::Raw76 { value } = *fields;
    KindRecord {
        kind: 77,
        padding: [0; 7],
        value: Payload { raw76: Raw76 { value, padding: [0; 52] } },
    }
}

/// The fixed C fields of the `Raw77` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw77 {
    /// The `value` field of this event.
    pub value: [u8; 77],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 51],
}

const _: () =
    assert!(size_of::<Raw77>() == 128 && align_of::<Raw77>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw77` variant.
pub(crate) fn publish_78(fields: &payloads_9::Raw77) -> KindRecord {
    let payloads_9::Raw77 { value } = *fields;
    KindRecord {
        kind: 78,
        padding: [0; 7],
        value: Payload { raw77: Raw77 { value, padding: [0; 51] } },
    }
}

/// The fixed C fields of the `Raw78` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw78 {
    /// The `value` field of this event.
    pub value: [u8; 78],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 50],
}

const _: () =
    assert!(size_of::<Raw78>() == 128 && align_of::<Raw78>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw78` variant.
pub(crate) fn publish_79(fields: &payloads_9::Raw78) -> KindRecord {
    let payloads_9::Raw78 { value } = *fields;
    KindRecord {
        kind: 79,
        padding: [0; 7],
        value: Payload { raw78: Raw78 { value, padding: [0; 50] } },
    }
}

/// The fixed C fields of the `Raw79` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw79 {
    /// The `value` field of this event.
    pub value: [u8; 79],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 49],
}

const _: () =
    assert!(size_of::<Raw79>() == 128 && align_of::<Raw79>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw79` variant.
pub(crate) fn publish_80(fields: &payloads_10::Raw79) -> KindRecord {
    let payloads_10::Raw79 { value } = *fields;
    KindRecord {
        kind: 80,
        padding: [0; 7],
        value: Payload { raw79: Raw79 { value, padding: [0; 49] } },
    }
}

/// The fixed C fields of the `Raw80` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw80 {
    /// The `value` field of this event.
    pub value: [u8; 80],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 48],
}

const _: () =
    assert!(size_of::<Raw80>() == 128 && align_of::<Raw80>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw80` variant.
pub(crate) fn publish_81(fields: &payloads_10::Raw80) -> KindRecord {
    let payloads_10::Raw80 { value } = *fields;
    KindRecord {
        kind: 81,
        padding: [0; 7],
        value: Payload { raw80: Raw80 { value, padding: [0; 48] } },
    }
}
