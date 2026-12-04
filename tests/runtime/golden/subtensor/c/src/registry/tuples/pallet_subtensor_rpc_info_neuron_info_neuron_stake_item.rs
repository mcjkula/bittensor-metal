//! The type `NeuronInfoRuntimeApi.get_neurons`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::pallet_subtensor_rpc_info_neuron_info_neuron_stake_item::PalletSubtensorRpcInfoNeuronInfoNeuronStakeItem;
use runtime_interface::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;

/// The fixed C fields of the `PalletSubtensorRpcInfoNeuronInfoNeuronStakeItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoNeuronInfoNeuronStakeItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoNeuronInfoNeuronStakeItemRecord>() == 40
        && align_of::<PalletSubtensorRpcInfoNeuronInfoNeuronStakeItemRecord>() == 8,
    "the initialized payload"
);

impl From<PalletSubtensorRpcInfoNeuronInfoNeuronStakeItem>
    for PalletSubtensorRpcInfoNeuronInfoNeuronStakeItemRecord
{
    fn from(decoded: PalletSubtensorRpcInfoNeuronInfoNeuronStakeItem) -> Self {
        let PalletSubtensorRpcInfoNeuronInfoNeuronStakeItem { field_0, field_1 } = decoded;
        Self { field_0, field_1 }
    }
}
