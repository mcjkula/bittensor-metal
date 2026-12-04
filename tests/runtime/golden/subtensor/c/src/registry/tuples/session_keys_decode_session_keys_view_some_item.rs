//! The type `SessionKeys.decode_session_keys`.

use runtime_interface::registry::sp_core::crypto::key_type_id::KeyTypeId;
use runtime_interface::registry::tuples::session_keys_decode_session_keys_view_some_item::SessionKeysDecodeSessionKeysViewSomeItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `SessionKeysDecodeSessionKeysViewSomeItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SessionKeysDecodeSessionKeysViewSomeItemRecord {
    /// The `field_0` field of this event.
    pub field_0: Cursor<16>,
    /// The `field_1` field of this event.
    pub field_1: KeyTypeId,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
}

const _: () = assert!(
    size_of::<SessionKeysDecodeSessionKeysViewSomeItemRecord>()
        == if size_of::<usize>() == 4 { 24 } else { 48 }
        && align_of::<SessionKeysDecodeSessionKeysViewSomeItemRecord>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<SessionKeysDecodeSessionKeysViewSomeItem<'_>>
    for SessionKeysDecodeSessionKeysViewSomeItemRecord
{
    fn from(decoded: SessionKeysDecodeSessionKeysViewSomeItem<'_>) -> Self {
        let SessionKeysDecodeSessionKeysViewSomeItem { field_0, field_1 } = decoded;
        Self {
            field_0: Cursor::<16>::start_counted(&field_0.remaining()),
            field_1,
            padding: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
        }
    }
}
