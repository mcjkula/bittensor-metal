//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_2`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::group_2::Group2;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The fixed C fields of the `Group2Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group2Record {
    /// The `weights_version` field of this event.
    pub weights_version: SpWeightsWeightV2WeightRefTime,
    /// The `weights_rate_limit` field of this event.
    pub weights_rate_limit: SpWeightsWeightV2WeightRefTime,
    /// The `activity_cutoff` field of this event.
    pub activity_cutoff: SpWeightsWeightV2WeightRefTime,
    /// The `max_validators` field of this event.
    pub max_validators: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `num_uids` field of this event.
    pub num_uids: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `max_uids` field of this event.
    pub max_uids: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `burn`.
    pub padding_burn: [u8; 2],
    /// The `burn` field of this event.
    pub burn: PalletContractsWasmCodeDeposit,
    /// The `difficulty` field of this event.
    pub difficulty: SpWeightsWeightV2WeightRefTime,
    /// The `registration_allowed` field of this event.
    pub registration_allowed: u8,
    /// The `pow_registration_allowed` field of this event.
    pub pow_registration_allowed: u8,
    /// The `immunity_period` field of this event.
    pub immunity_period: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `min_difficulty`.
    pub padding_min_difficulty: [u8; 4],
    /// The `min_difficulty` field of this event.
    pub min_difficulty: SpWeightsWeightV2WeightRefTime,
}

const _: () = assert!(
    size_of::<Group2Record>() == 64 && align_of::<Group2Record>() == 8,
    "the initialized payload"
);

impl From<Group2> for Group2Record {
    fn from(decoded: Group2) -> Self {
        let Group2 {
            weights_version,
            weights_rate_limit,
            activity_cutoff,
            max_validators,
            num_uids,
            max_uids,
            burn,
            difficulty,
            registration_allowed,
            pow_registration_allowed,
            immunity_period,
            min_difficulty,
        } = decoded;
        Self {
            weights_version,
            weights_rate_limit,
            activity_cutoff,
            max_validators,
            num_uids,
            max_uids,
            padding_burn: [0; 2],
            burn,
            difficulty,
            registration_allowed,
            pow_registration_allowed,
            immunity_period,
            padding_min_difficulty: [0; 4],
            min_difficulty,
        }
    }
}
