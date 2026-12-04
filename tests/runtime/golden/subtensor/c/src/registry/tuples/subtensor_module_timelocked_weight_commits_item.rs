//! The type `SubtensorModule.TimelockedWeightCommits`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::subtensor_module_timelocked_weight_commits_item::SubtensorModuleTimelockedWeightCommitsItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `SubtensorModuleTimelockedWeightCommitsItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleTimelockedWeightCommitsItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: u64,
    /// The `field_2` field of this event.
    pub field_2: Cursor<16>,
    /// The initialized bytes before `field_3`.
    pub padding_field_3: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `field_3` field of this event.
    pub field_3: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleTimelockedWeightCommitsItemRecord>()
        == if size_of::<usize>() == 4 { 72 } else { 88 }
        && align_of::<SubtensorModuleTimelockedWeightCommitsItemRecord>() == 8,
    "the initialized payload"
);

impl From<SubtensorModuleTimelockedWeightCommitsItem<'_>>
    for SubtensorModuleTimelockedWeightCommitsItemRecord
{
    fn from(decoded: SubtensorModuleTimelockedWeightCommitsItem<'_>) -> Self {
        let SubtensorModuleTimelockedWeightCommitsItem { field_0, field_1, field_2, field_3 } =
            decoded;
        Self {
            field_0,
            field_1,
            field_2: Cursor::<16>::start_counted(&field_2.remaining()),
            padding_field_3: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            field_3,
        }
    }
}
