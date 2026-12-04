//! The type `subtensor_runtime_common.proxy.FilterMode`.

use runtime_interface::registry::subtensor_runtime_common::proxy::filter_mode::FilterMode;

use crate::sequence::Cursor;

/// The fixed C fields of the `Allow` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Allow {
    /// The `value` field of this event.
    pub value: Cursor<828>,
}

const _: () = assert!(
    size_of::<Allow>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<Allow>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Allow` payload.
    pub allow: Allow,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 20 } else { 40 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct FilterModeRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<FilterModeRecord>() == if size_of::<usize>() == 4 { 24 } else { 48 }
        && align_of::<FilterModeRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(FilterModeRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<FilterMode<'_>> for FilterModeRecord {
    fn from(event: FilterMode<'_>) -> Self {
        let (kind, value) = match event {
            FilterMode::AllowAll => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 20 } else { 40 }] })
            }
            FilterMode::Allow { value } => (
                1,
                Payload {
                    allow: Allow { value: Cursor::<828>::start_counted(&value.remaining()) },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
