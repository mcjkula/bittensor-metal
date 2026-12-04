//! The type `sp_inherents.InherentData`.

use runtime_interface::registry::sp_inherents::inherent::Inherent;

use crate::sequence::Cursor;

/// The fixed C fields of the `InherentRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct InherentRecord {
    /// The `data` field of this event.
    pub data: Cursor<639>,
}

const _: () = assert!(
    size_of::<InherentRecord>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<InherentRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Inherent<'_>> for InherentRecord {
    fn from(decoded: Inherent<'_>) -> Self {
        let Inherent { data } = decoded;
        Self { data: Cursor::<639>::start_counted(&data.remaining()) }
    }
}
