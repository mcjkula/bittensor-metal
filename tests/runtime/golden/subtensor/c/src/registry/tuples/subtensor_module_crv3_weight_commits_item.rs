//! The type `SubtensorModule.CRV3WeightCommits`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::subtensor_module_crv3_weight_commits_item::SubtensorModuleCrv3WeightCommitsItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `SubtensorModuleCrv3WeightCommitsItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleCrv3WeightCommitsItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: Cursor<16>,
    /// The initialized bytes before `field_2`.
    pub padding_field_2: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `field_2` field of this event.
    pub field_2: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleCrv3WeightCommitsItemRecord>()
        == if size_of::<usize>() == 4 { 64 } else { 80 }
        && align_of::<SubtensorModuleCrv3WeightCommitsItemRecord>() == 8,
    "the initialized payload"
);

impl From<SubtensorModuleCrv3WeightCommitsItem<'_>> for SubtensorModuleCrv3WeightCommitsItemRecord {
    fn from(decoded: SubtensorModuleCrv3WeightCommitsItem<'_>) -> Self {
        let SubtensorModuleCrv3WeightCommitsItem { field_0, field_1, field_2 } = decoded;
        Self {
            field_0,
            field_1: Cursor::<16>::start_counted(&field_1.remaining()),
            padding_field_2: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            field_2,
        }
    }
}
