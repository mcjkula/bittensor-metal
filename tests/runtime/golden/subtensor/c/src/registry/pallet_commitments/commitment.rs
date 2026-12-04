//! The type `pallet_commitments.types.CommitmentInfo`.

use runtime_interface::registry::pallet_commitments::commitment::Commitment;

use crate::sequence::Cursor;

/// The fixed C fields of the `CommitmentRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CommitmentRecord {
    /// The `fields` field of this event.
    pub fields: Cursor<318>,
}

const _: () = assert!(
    size_of::<CommitmentRecord>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<CommitmentRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Commitment<'_>> for CommitmentRecord {
    fn from(decoded: Commitment<'_>) -> Self {
        let Commitment { fields } = decoded;
        Self { fields: Cursor::<318>::start_counted(&fields.remaining()) }
    }
}
