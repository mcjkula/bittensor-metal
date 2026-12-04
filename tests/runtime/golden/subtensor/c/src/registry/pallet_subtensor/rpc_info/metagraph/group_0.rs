//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_0`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::group_0::Group0;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `Group0Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group0Record {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The initialized bytes before `name`.
    pub padding_name: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `name` field of this event.
    pub name: Cursor<727>,
    /// The `symbol` field of this event.
    pub symbol: Cursor<727>,
    /// The `identity` field of this event.
    pub identity: OptionKindRecord,
    /// The `network_registered_at` field of this event.
    pub network_registered_at: SpWeightsWeightV2WeightRefTime,
    /// The `owner_hotkey` field of this event.
    pub owner_hotkey: AccountId32,
    /// The `owner_coldkey` field of this event.
    pub owner_coldkey: AccountId32,
    /// The `block` field of this event.
    pub block: SpWeightsWeightV2WeightRefTime,
    /// The `tempo` field of this event.
    pub tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `last_step`.
    pub padding_last_step: [u8; 6],
    /// The `last_step` field of this event.
    pub last_step: SpWeightsWeightV2WeightRefTime,
    /// The `blocks_since_last_step` field of this event.
    pub blocks_since_last_step: SpWeightsWeightV2WeightRefTime,
    /// The `subnet_emission` field of this event.
    pub subnet_emission: SpWeightsWeightV2WeightRefTime,
}

const _: () = assert!(
    size_of::<Group0Record>() == if size_of::<usize>() == 4 { 320 } else { 528 }
        && align_of::<Group0Record>() == 8,
    "the initialized payload"
);

impl From<Group0<'_>> for Group0Record {
    fn from(decoded: Group0<'_>) -> Self {
        let Group0 {
            netuid,
            name,
            symbol,
            identity,
            network_registered_at,
            owner_hotkey,
            owner_coldkey,
            block,
            tempo,
            last_step,
            blocks_since_last_step,
            subnet_emission,
        } = decoded;
        Self {
            netuid,
            padding_name: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            name: Cursor::<727>::start_counted(&name.remaining()),
            symbol: Cursor::<727>::start_counted(&symbol.remaining()),
            identity: OptionKindRecord::from(identity),
            network_registered_at,
            owner_hotkey,
            owner_coldkey,
            block,
            tempo,
            padding_last_step: [0; 6],
            last_step,
            blocks_since_last_step,
            subnet_emission,
        }
    }
}
