//! The type `StakeInfoRuntimeApi.get_stake_info_for_coldkeys`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::stake_info_runtime_api_get_stake_info_for_coldkeys_item::StakeInfoRuntimeApiGetStakeInfoForColdkeysItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `StakeInfoRuntimeApiGetStakeInfoForColdkeysItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StakeInfoRuntimeApiGetStakeInfoForColdkeysItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: Cursor<777>,
}

const _: () = assert!(
    size_of::<StakeInfoRuntimeApiGetStakeInfoForColdkeysItemRecord>()
        == if size_of::<usize>() == 4 { 52 } else { 72 }
        && align_of::<StakeInfoRuntimeApiGetStakeInfoForColdkeysItemRecord>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<StakeInfoRuntimeApiGetStakeInfoForColdkeysItem<'_>>
    for StakeInfoRuntimeApiGetStakeInfoForColdkeysItemRecord
{
    fn from(decoded: StakeInfoRuntimeApiGetStakeInfoForColdkeysItem<'_>) -> Self {
        let StakeInfoRuntimeApiGetStakeInfoForColdkeysItem { field_0, field_1 } = decoded;
        Self { field_0, field_1: Cursor::<777>::start_counted(&field_1.remaining()) }
    }
}
