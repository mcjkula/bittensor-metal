//! The type `pallet_subtensor.rpc_info.delegate_info.DelegateInfo`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::compact::pallet_subtensor_rpc_info_delegate_info_delegate_take::PalletSubtensorRpcInfoDelegateInfoDelegateTake;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;
use crate::sequence::{
    pallet_subtensor_pallet_event_view_batch_weights_completed_field0,
    pallet_subtensor_rpc_info_delegate_info_delegate_nominators,
};

/// The decoded fields of `pallet_subtensor.rpc_info.delegate_info.DelegateInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Delegate<'input> {
    /// The `delegate_ss58` field of this event.
    pub delegate_ss58: AccountId32,
    /// The `take` field of this event.
    pub take: PalletSubtensorRpcInfoDelegateInfoDelegateTake,
    /// The `nominators` field of this event.
    pub nominators: pallet_subtensor_rpc_info_delegate_info_delegate_nominators::Cursor<'input>,
    /// The `owner_ss58` field of this event.
    pub owner_ss58: AccountId32,
    /// The `registrations` field of this event.
    pub registrations:
        pallet_subtensor_pallet_event_view_batch_weights_completed_field0::Cursor<'input>,
    /// The `validator_permits` field of this event.
    pub validator_permits:
        pallet_subtensor_pallet_event_view_batch_weights_completed_field0::Cursor<'input>,
    /// The `return_per_1000` field of this event.
    pub return_per_1000: SpWeightsWeightV2WeightRefTime,
    /// The `total_daily_return` field of this event.
    pub total_daily_return: SpWeightsWeightV2WeightRefTime,
}

impl<'input> Delegate<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (delegate_ss58, rest) = AccountId32::decode(rest)?;
        let (take, rest) = PalletSubtensorRpcInfoDelegateInfoDelegateTake::decode(rest)?;
        let (nominators, rest) =
            pallet_subtensor_rpc_info_delegate_info_delegate_nominators::Cursor::read_event(rest)?;
        let (owner_ss58, rest) = AccountId32::decode(rest)?;
        let (registrations, rest) =
            pallet_subtensor_pallet_event_view_batch_weights_completed_field0::Cursor::read_event(
                rest,
            )?;
        let (validator_permits, rest) =
            pallet_subtensor_pallet_event_view_batch_weights_completed_field0::Cursor::read_event(
                rest,
            )?;
        let (return_per_1000, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (total_daily_return, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        Ok((
            Self {
                delegate_ss58,
                take,
                nominators,
                owner_ss58,
                registrations,
                validator_permits,
                return_per_1000,
                total_daily_return,
            },
            rest,
        ))
    }
}
