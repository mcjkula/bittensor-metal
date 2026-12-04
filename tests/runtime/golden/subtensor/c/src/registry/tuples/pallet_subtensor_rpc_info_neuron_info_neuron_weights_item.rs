//! The type `NeuronInfoRuntimeApi.get_neurons`.

use runtime_interface::registry::tuples::pallet_subtensor_rpc_info_neuron_info_neuron_weights_item::PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItem;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;

/// The fixed C fields of the `PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItemRecord {
    /// The `field_0` field of this event.
    pub field_0: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `field_1` field of this event.
    pub field_1: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItemRecord>() == 4
        && align_of::<PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItemRecord>() == 2,
    "the initialized payload"
);

impl From<PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItem>
    for PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItemRecord
{
    fn from(decoded: PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItem) -> Self {
        let PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItem { field_0, field_1 } = decoded;
        Self { field_0, field_1 }
    }
}
