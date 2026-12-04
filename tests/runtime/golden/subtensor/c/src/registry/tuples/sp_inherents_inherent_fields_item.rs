//! The type `sp_inherents.CheckInherentsResult`.

use runtime_interface::registry::tuples::sp_inherents_inherent_fields_item::SpInherentsInherentFieldsItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `SpInherentsInherentFieldsItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SpInherentsInherentFieldsItemRecord {
    /// The `field_0` field of this event.
    pub field_0: [u8; 8],
    /// The `field_1` field of this event.
    pub field_1: Cursor<16>,
}

const _: () = assert!(
    size_of::<SpInherentsInherentFieldsItemRecord>()
        == if size_of::<usize>() == 4 { 28 } else { 48 }
        && align_of::<SpInherentsInherentFieldsItemRecord>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<SpInherentsInherentFieldsItem<'_>> for SpInherentsInherentFieldsItemRecord {
    fn from(decoded: SpInherentsInherentFieldsItem<'_>) -> Self {
        let SpInherentsInherentFieldsItem { field_0, field_1 } = decoded;
        Self { field_0, field_1: Cursor::<16>::start_counted(&field_1.remaining()) }
    }
}
