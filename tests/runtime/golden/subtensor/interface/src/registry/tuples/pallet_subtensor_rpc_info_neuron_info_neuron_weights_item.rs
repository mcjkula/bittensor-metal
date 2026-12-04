//! The type `NeuronInfoRuntimeApi.get_neurons`.

use crate::fixed::DecodeError;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;

/// The decoded fields of `NeuronInfoRuntimeApi.get_neurons`.
#[derive(Debug, Clone, Copy)]
pub struct PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItem {
    /// The `field_0` field of this event.
    pub field_0: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `field_1` field of this event.
    pub field_1: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
}

impl PalletSubtensorRpcInfoNeuronInfoNeuronWeightsItem {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (field_0, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (field_1, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
