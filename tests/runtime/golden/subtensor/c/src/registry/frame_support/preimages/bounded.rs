//! The type `frame_support.traits.preimages.Bounded`.

use runtime_interface::registry::frame_support::preimages::bounded::Bounded;
use runtime_interface::registry::primitive_types::h256;

use crate::sequence::Cursor;

/// The fixed C fields of the `Legacy` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Legacy {
    /// The `hash` field of this event.
    pub hash: h256::H256,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 8 }],
}

const _: () = assert!(
    size_of::<Legacy>() == if size_of::<usize>() == 4 { 36 } else { 40 }
        && align_of::<Legacy>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Inline` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Inline {
    /// The `value` field of this event.
    pub value: Cursor<16>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 16 } else { 0 }],
}

const _: () = assert!(
    size_of::<Inline>() == if size_of::<usize>() == 4 { 36 } else { 40 }
        && align_of::<Inline>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `Lookup` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Lookup {
    /// The `hash` field of this event.
    pub hash: h256::H256,
    /// The `len` field of this event.
    pub len: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
}

const _: () = assert!(
    size_of::<Lookup>() == if size_of::<usize>() == 4 { 36 } else { 40 }
        && align_of::<Lookup>() == 4,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Legacy` payload.
    pub legacy: Legacy,
    /// The `Inline` payload.
    pub inline: Inline,
    /// The `Lookup` payload.
    pub lookup: Lookup,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 36 } else { 40 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 36 } else { 40 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BoundedRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<BoundedRecord>() == if size_of::<usize>() == 4 { 40 } else { 48 }
        && align_of::<BoundedRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(BoundedRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<Bounded<'_>> for BoundedRecord {
    fn from(event: Bounded<'_>) -> Self {
        let (kind, value) = match event {
            Bounded::Legacy { hash } => (
                0,
                Payload {
                    legacy: Legacy {
                        hash,
                        padding: [0; if size_of::<usize>() == 4 { 4 } else { 8 }],
                    },
                },
            ),
            Bounded::Inline { value } => (
                1,
                Payload {
                    inline: Inline {
                        value: Cursor::<16>::start_counted(&value.remaining()),
                        padding: [0; if size_of::<usize>() == 4 { 16 } else { 0 }],
                    },
                },
            ),
            Bounded::Lookup { hash, len } => (
                2,
                Payload {
                    lookup: Lookup {
                        hash,
                        len,
                        padding: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
