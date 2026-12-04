//! The type `pallet_subtensor.rpc_info.neuron_info.NeuronInfo`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::axon::Axon;
use crate::registry::pallet_subtensor::pallet::prometheus::Prometheus;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::compact::pallet_subtensor_rpc_info_delegate_info_delegate_take::PalletSubtensorRpcInfoDelegateInfoDelegateTake;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;
use crate::sequence::{pallet_subtensor_rpc_info_neuron_info_neuron_stake, pallet_subtensor_rpc_info_neuron_info_neuron_weights};

/// The decoded fields of `pallet_subtensor.rpc_info.neuron_info.NeuronInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Neuron<'input> {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `uid` field of this event.
    pub uid: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `active` field of this event.
    pub active: u8,
    /// The `axon_info` field of this event.
    pub axon_info: Axon,
    /// The `prometheus_info` field of this event.
    pub prometheus_info: Prometheus,
    /// The `stake` field of this event.
    pub stake: pallet_subtensor_rpc_info_neuron_info_neuron_stake::Cursor<'input>,
    /// The `rank` field of this event.
    pub rank: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `emission` field of this event.
    pub emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `incentive` field of this event.
    pub incentive: PalletSubtensorRpcInfoDelegateInfoDelegateTake,
    /// The `consensus` field of this event.
    pub consensus: PalletSubtensorRpcInfoDelegateInfoDelegateTake,
    /// The `trust` field of this event.
    pub trust: PalletSubtensorRpcInfoDelegateInfoDelegateTake,
    /// The `validator_trust` field of this event.
    pub validator_trust: PalletSubtensorRpcInfoDelegateInfoDelegateTake,
    /// The `dividends` field of this event.
    pub dividends: PalletSubtensorRpcInfoDelegateInfoDelegateTake,
    /// The `last_update` field of this event.
    pub last_update: SpWeightsWeightV2WeightRefTime,
    /// The `validator_permit` field of this event.
    pub validator_permit: u8,
    /// The `weights` field of this event.
    pub weights: pallet_subtensor_rpc_info_neuron_info_neuron_weights::Cursor<'input>,
    /// The `bonds` field of this event.
    pub bonds: pallet_subtensor_rpc_info_neuron_info_neuron_weights::Cursor<'input>,
    /// The `pruning_score` field of this event.
    pub pruning_score: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
}

impl<'input> Neuron<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (coldkey, rest) = AccountId32::decode(rest)?;
        let (uid, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (active, rest) = fixed::boolean(rest)?;
        let (axon_info, rest) = Axon::decode(rest)?;
        let (prometheus_info, rest) = Prometheus::decode(rest)?;
        let (stake, rest) =
            pallet_subtensor_rpc_info_neuron_info_neuron_stake::Cursor::read_event(rest)?;
        let (rank, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (emission, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (incentive, rest) = PalletSubtensorRpcInfoDelegateInfoDelegateTake::decode(rest)?;
        let (consensus, rest) = PalletSubtensorRpcInfoDelegateInfoDelegateTake::decode(rest)?;
        let (trust, rest) = PalletSubtensorRpcInfoDelegateInfoDelegateTake::decode(rest)?;
        let (validator_trust, rest) = PalletSubtensorRpcInfoDelegateInfoDelegateTake::decode(rest)?;
        let (dividends, rest) = PalletSubtensorRpcInfoDelegateInfoDelegateTake::decode(rest)?;
        let (last_update, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (validator_permit, rest) = fixed::boolean(rest)?;
        let (weights, rest) =
            pallet_subtensor_rpc_info_neuron_info_neuron_weights::Cursor::read_event(rest)?;
        let (bonds, rest) =
            pallet_subtensor_rpc_info_neuron_info_neuron_weights::Cursor::read_event(rest)?;
        let (pruning_score, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        Ok((
            Self {
                hotkey,
                coldkey,
                uid,
                netuid,
                active,
                axon_info,
                prometheus_info,
                stake,
                rank,
                emission,
                incentive,
                consensus,
                trust,
                validator_trust,
                dividends,
                last_update,
                validator_permit,
                weights,
                bonds,
                pruning_score,
            },
            rest,
        ))
    }
}
