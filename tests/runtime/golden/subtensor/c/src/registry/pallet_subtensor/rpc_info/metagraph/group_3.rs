//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_3`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::group_3::Group3;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The fixed C fields of the `Group3Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group3Record {
    /// The `max_difficulty` field of this event.
    pub max_difficulty: SpWeightsWeightV2WeightRefTime,
    /// The `min_burn` field of this event.
    pub min_burn: PalletContractsWasmCodeDeposit,
    /// The `max_burn` field of this event.
    pub max_burn: PalletContractsWasmCodeDeposit,
    /// The `adjustment_alpha` field of this event.
    pub adjustment_alpha: SpWeightsWeightV2WeightRefTime,
    /// The `adjustment_interval` field of this event.
    pub adjustment_interval: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `target_regs_per_interval` field of this event.
    pub target_regs_per_interval: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `max_regs_per_block` field of this event.
    pub max_regs_per_block: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `serving_rate_limit`.
    pub padding_serving_rate_limit: [u8; 2],
    /// The `serving_rate_limit` field of this event.
    pub serving_rate_limit: SpWeightsWeightV2WeightRefTime,
    /// The `commit_reveal_weights_enabled` field of this event.
    pub commit_reveal_weights_enabled: u8,
    /// The initialized bytes before `commit_reveal_period`.
    pub padding_commit_reveal_period: [u8; 7],
    /// The `commit_reveal_period` field of this event.
    pub commit_reveal_period: SpWeightsWeightV2WeightRefTime,
    /// The `liquid_alpha_enabled` field of this event.
    pub liquid_alpha_enabled: u8,
    /// The initialized bytes before `alpha_high`.
    pub padding_alpha_high: [u8; 1],
    /// The `alpha_high` field of this event.
    pub alpha_high: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `alpha_low` field of this event.
    pub alpha_low: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 2],
}

const _: () = assert!(
    size_of::<Group3Record>() == 72 && align_of::<Group3Record>() == 8,
    "the initialized payload"
);

impl From<Group3> for Group3Record {
    fn from(decoded: Group3) -> Self {
        let Group3 {
            max_difficulty,
            min_burn,
            max_burn,
            adjustment_alpha,
            adjustment_interval,
            target_regs_per_interval,
            max_regs_per_block,
            serving_rate_limit,
            commit_reveal_weights_enabled,
            commit_reveal_period,
            liquid_alpha_enabled,
            alpha_high,
            alpha_low,
        } = decoded;
        Self {
            max_difficulty,
            min_burn,
            max_burn,
            adjustment_alpha,
            adjustment_interval,
            target_regs_per_interval,
            max_regs_per_block,
            padding_serving_rate_limit: [0; 2],
            serving_rate_limit,
            commit_reveal_weights_enabled,
            padding_commit_reveal_period: [0; 7],
            commit_reveal_period,
            liquid_alpha_enabled,
            padding_alpha_high: [0; 1],
            alpha_high,
            alpha_low,
            padding: [0; 2],
        }
    }
}
