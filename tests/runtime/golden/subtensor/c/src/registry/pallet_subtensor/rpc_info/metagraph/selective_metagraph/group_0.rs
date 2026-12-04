//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_0`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_0::Group0;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;

use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;
use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_name,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo,
};

/// The fixed C fields of the `Group0Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group0Record {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The initialized bytes before `name`.
    pub padding_name: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `name` field of this event.
    pub name: pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::OptionKindRecord,
    /// The `symbol` field of this event.
    pub symbol: pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::OptionKindRecord,
    /// The `identity` field of this event.
    pub identity: pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity::OptionKindRecord,
    /// The initialized bytes before `network_registered_at`.
    pub padding_network_registered_at: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `network_registered_at` field of this event.
    pub network_registered_at: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `owner_hotkey` field of this event.
    pub owner_hotkey: OptionalAccountId32,
    /// The `owner_coldkey` field of this event.
    pub owner_coldkey: OptionalAccountId32,
    /// The initialized bytes before `block`.
    pub padding_block: [u8; 6],
    /// The `block` field of this event.
    pub block: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `tempo` field of this event.
    pub tempo: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The initialized bytes before `last_step`.
    pub padding_last_step: [u8; 4],
    /// The `last_step` field of this event.
    pub last_step: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `blocks_since_last_step` field of this event.
    pub blocks_since_last_step: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `subnet_emission` field of this event.
    pub subnet_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
}

const _: () = assert!(
    size_of::<Group0Record>() == if size_of::<usize>() == 4 { 384 } else { 600 }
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
        Self { netuid, padding_name: [0; if size_of::<usize>() == 4 { 2 } else { 6 }], name: pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::OptionKindRecord::from(name), symbol: pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::OptionKindRecord::from(symbol), identity: pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity::OptionKindRecord::from(identity), padding_network_registered_at: [0; if size_of::<usize>() == 4 { 4 } else { 0 }], network_registered_at: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(network_registered_at), owner_hotkey: OptionalAccountId32::from(owner_hotkey), owner_coldkey: OptionalAccountId32::from(owner_coldkey), padding_block: [0; 6], block: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(block), tempo: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(tempo), padding_last_step: [0; 4], last_step: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(last_step), blocks_since_last_step: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(blocks_since_last_step), subnet_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(subnet_emission), }
    }
}
