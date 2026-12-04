//! The type `sp_runtime.generic.digest.Digest`.

use runtime_interface::registry::sp_runtime::generic::digest::view::DigestView;

use crate::sequence::Cursor;

/// The fixed C fields of the `DigestViewRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DigestViewRecord {
    /// The `logs` field of this event.
    pub logs: Cursor<18>,
}

const _: () = assert!(
    size_of::<DigestViewRecord>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<DigestViewRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<DigestView<'_>> for DigestViewRecord {
    fn from(decoded: DigestView<'_>) -> Self {
        let DigestView { logs } = decoded;
        Self { logs: Cursor::<18>::start_counted(&logs.remaining()) }
    }
}
