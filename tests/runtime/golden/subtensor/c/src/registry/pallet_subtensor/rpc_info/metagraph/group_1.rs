//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_1`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::group_1::Group1;
use runtime_interface::registry::substrate_fixed::fixed_i128::FixedI128;
use runtime_interface::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;

/// The fixed C fields of the `Group1Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group1Record {
    /// The `alpha_in` field of this event.
    pub alpha_in: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `alpha_out` field of this event.
    pub alpha_out: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `tao_in` field of this event.
    pub tao_in: PalletContractsWasmCodeDeposit,
    /// The `alpha_out_emission` field of this event.
    pub alpha_out_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `alpha_in_emission` field of this event.
    pub alpha_in_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `tao_in_emission` field of this event.
    pub tao_in_emission: PalletContractsWasmCodeDeposit,
    /// The `pending_alpha_emission` field of this event.
    pub pending_alpha_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `pending_root_emission` field of this event.
    pub pending_root_emission: PalletContractsWasmCodeDeposit,
    /// The `subnet_volume` field of this event.
    pub subnet_volume: [u8; 16],
    /// The `moving_price` field of this event.
    pub moving_price: FixedI128,
    /// The `rho` field of this event.
    pub rho: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `kappa` field of this event.
    pub kappa: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `min_allowed_weights` field of this event.
    pub min_allowed_weights: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `max_weights_limit` field of this event.
    pub max_weights_limit: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
}

const _: () = assert!(
    size_of::<Group1Record>() == 104 && align_of::<Group1Record>() == 8,
    "the initialized payload"
);

impl From<Group1> for Group1Record {
    fn from(decoded: Group1) -> Self {
        let Group1 {
            alpha_in,
            alpha_out,
            tao_in,
            alpha_out_emission,
            alpha_in_emission,
            tao_in_emission,
            pending_alpha_emission,
            pending_root_emission,
            subnet_volume,
            moving_price,
            rho,
            kappa,
            min_allowed_weights,
            max_weights_limit,
        } = decoded;
        Self {
            alpha_in,
            alpha_out,
            tao_in,
            alpha_out_emission,
            alpha_in_emission,
            tao_in_emission,
            pending_alpha_emission,
            pending_root_emission,
            subnet_volume,
            moving_price,
            rho,
            kappa,
            min_allowed_weights,
            max_weights_limit,
        }
    }
}
