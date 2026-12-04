//! The type `pallet_subtensor.rpc_info.delegate_info.DelegateInfo`.

use runtime_interface::registry::pallet_subtensor::rpc_info::delegate_info::delegate::Delegate;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_delegate_info_delegate_take::PalletSubtensorRpcInfoDelegateInfoDelegateTake;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::sequence::Cursor;

/// The fixed C fields of the `DelegateRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DelegateRecord {
    /// The `delegate_ss58` field of this event.
    pub delegate_ss58: AccountId32,
    /// The `take` field of this event.
    pub take: PalletSubtensorRpcInfoDelegateInfoDelegateTake,
    /// The initialized bytes before `nominators`.
    pub padding_nominators: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `nominators` field of this event.
    pub nominators: Cursor<694>,
    /// The `owner_ss58` field of this event.
    pub owner_ss58: AccountId32,
    /// The `registrations` field of this event.
    pub registrations: Cursor<53>,
    /// The `validator_permits` field of this event.
    pub validator_permits: Cursor<53>,
    /// The `return_per_1000` field of this event.
    pub return_per_1000: SpWeightsWeightV2WeightRefTime,
    /// The `total_daily_return` field of this event.
    pub total_daily_return: SpWeightsWeightV2WeightRefTime,
}

const _: () = assert!(
    size_of::<DelegateRecord>() == if size_of::<usize>() == 4 { 144 } else { 208 }
        && align_of::<DelegateRecord>() == 8,
    "the initialized payload"
);

impl From<Delegate<'_>> for DelegateRecord {
    fn from(decoded: Delegate<'_>) -> Self {
        let Delegate {
            delegate_ss58,
            take,
            nominators,
            owner_ss58,
            registrations,
            validator_permits,
            return_per_1000,
            total_daily_return,
        } = decoded;
        Self {
            delegate_ss58,
            take,
            padding_nominators: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            nominators: Cursor::<694>::start_counted(&nominators.remaining()),
            owner_ss58,
            registrations: Cursor::<53>::start_counted(&registrations.remaining()),
            validator_permits: Cursor::<53>::start_counted(&validator_permits.remaining()),
            return_per_1000,
            total_daily_return,
        }
    }
}
