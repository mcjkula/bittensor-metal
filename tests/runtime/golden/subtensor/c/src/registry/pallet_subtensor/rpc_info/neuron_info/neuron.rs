//! The type `pallet_subtensor.rpc_info.neuron_info.NeuronInfo`.

use runtime_interface::registry::pallet_subtensor::rpc_info::neuron_info::neuron::Neuron;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_delegate_info_delegate_take::PalletSubtensorRpcInfoDelegateInfoDelegateTake;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::registry::pallet_subtensor::pallet::axon::AxonRecord;
use crate::registry::pallet_subtensor::pallet::prometheus::PrometheusRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `NeuronRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NeuronRecord {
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
    /// The initialized bytes before `axon_info`.
    pub padding_axon_info: [u8; 3],
    /// The `axon_info` field of this event.
    pub axon_info: AxonRecord,
    /// The `prometheus_info` field of this event.
    pub prometheus_info: PrometheusRecord,
    /// The `stake` field of this event.
    pub stake: Cursor<705>,
    /// The `rank` field of this event.
    pub rank: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `emission`.
    pub padding_emission: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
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
    /// The initialized bytes before `last_update`.
    pub padding_last_update: [u8; 6],
    /// The `last_update` field of this event.
    pub last_update: SpWeightsWeightV2WeightRefTime,
    /// The `validator_permit` field of this event.
    pub validator_permit: u8,
    /// The initialized bytes before `weights`.
    pub padding_weights: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The `weights` field of this event.
    pub weights: Cursor<162>,
    /// The `bonds` field of this event.
    pub bonds: Cursor<162>,
    /// The `pruning_score` field of this event.
    pub pruning_score: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
}

const _: () = assert!(
    size_of::<NeuronRecord>() == if size_of::<usize>() == 4 { 248 } else { 320 }
        && align_of::<NeuronRecord>() == 8,
    "the initialized payload"
);

impl From<Neuron<'_>> for NeuronRecord {
    fn from(decoded: Neuron<'_>) -> Self {
        let Neuron {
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
        } = decoded;
        Self {
            hotkey,
            coldkey,
            uid,
            netuid,
            active,
            padding_axon_info: [0; 3],
            axon_info: AxonRecord::from(axon_info),
            prometheus_info: PrometheusRecord::from(prometheus_info),
            stake: Cursor::<705>::start_counted(&stake.remaining()),
            rank,
            padding_emission: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            emission,
            incentive,
            consensus,
            trust,
            validator_trust,
            dividends,
            padding_last_update: [0; 6],
            last_update,
            validator_permit,
            padding_weights: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
            weights: Cursor::<162>::start_counted(&weights.remaining()),
            bonds: Cursor::<162>::start_counted(&bonds.remaining()),
            pruning_score,
            padding: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
        }
    }
}
