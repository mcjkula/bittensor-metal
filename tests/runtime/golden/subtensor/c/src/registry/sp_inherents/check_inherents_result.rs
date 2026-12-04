//! The type `sp_inherents.CheckInherentsResult`.

use runtime_interface::registry::sp_inherents::check_inherents_result::CheckInherentsResult;

use crate::registry::sp_inherents::inherent::InherentRecord;

/// The fixed C fields of the `CheckInherentsResultRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CheckInherentsResultRecord {
    /// The `okay` field of this event.
    pub okay: u8,
    /// The `fatal_error` field of this event.
    pub fatal_error: u8,
    /// The initialized bytes before `errors`.
    pub padding_errors: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `errors` field of this event.
    pub errors: InherentRecord,
}

const _: () = assert!(
    size_of::<CheckInherentsResultRecord>() == if size_of::<usize>() == 4 { 24 } else { 48 }
        && align_of::<CheckInherentsResultRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<CheckInherentsResult<'_>> for CheckInherentsResultRecord {
    fn from(decoded: CheckInherentsResult<'_>) -> Self {
        let CheckInherentsResult { okay, fatal_error, errors } = decoded;
        Self {
            okay,
            fatal_error,
            padding_errors: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            errors: InherentRecord::from(errors),
        }
    }
}
