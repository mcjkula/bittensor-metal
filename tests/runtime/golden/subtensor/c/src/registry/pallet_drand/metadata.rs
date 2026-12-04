//! The type `pallet_drand.types.Metadata`.

use runtime_interface::registry::pallet_drand::metadata::Metadata;

use crate::sequence::Cursor;

/// The fixed C fields of the `MetadataRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MetadataRecord {
    /// The `beacon_id` field of this event.
    pub beacon_id: Cursor<16>,
}

const _: () = assert!(
    size_of::<MetadataRecord>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<MetadataRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Metadata<'_>> for MetadataRecord {
    fn from(decoded: Metadata<'_>) -> Self {
        let Metadata { beacon_id } = decoded;
        Self { beacon_id: Cursor::<16>::start_counted(&beacon_id.remaining()) }
    }
}
