//! The type `pallet_hashed_accounts.mldsa.DerivedAuthorityRecord`.

use runtime_interface::registry::pallet_hashed_accounts::mldsa::derived_authority_record::DerivedAuthorityRecord;

use crate::registry::pallet_hashed_accounts::mldsa::derived_descriptor::DerivedDescriptorRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `DerivedAuthorityRecordRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DerivedAuthorityRecordRecord {
    /// The `descriptor` field of this event.
    pub descriptor: DerivedDescriptorRecord,
    /// The `pq_dependencies` field of this event.
    pub pq_dependencies: Cursor<157>,
    /// The `depth` field of this event.
    pub depth: u8,
    /// The initialized bytes before `nodes`.
    pub padding_nodes: [u8; 3],
    /// The `nodes` field of this event.
    pub nodes: u32,
}

const _: () = assert!(
    size_of::<DerivedAuthorityRecordRecord>() == if size_of::<usize>() == 4 { 96 } else { 144 }
        && align_of::<DerivedAuthorityRecordRecord>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<DerivedAuthorityRecord<'_>> for DerivedAuthorityRecordRecord {
    fn from(decoded: DerivedAuthorityRecord<'_>) -> Self {
        let DerivedAuthorityRecord { descriptor, pq_dependencies, depth, nodes } = decoded;
        Self {
            descriptor: DerivedDescriptorRecord::from(descriptor),
            pq_dependencies: Cursor::<157>::start_counted(&pq_dependencies.remaining()),
            depth,
            padding_nodes: [0; 3],
            nodes,
        }
    }
}
