//! The C layout `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoSubnetInfoSubnetHyperparams`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::subnet_hyperparams;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The frozen C layout
/// `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoSubnetInfoSubnetHyperparams`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubnetHyperparams {
    /// The decoded `rho` field.
    pub rho: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The decoded `kappa` field.
    pub kappa: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The decoded `immunity_period` field.
    pub immunity_period: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The decoded `min_allowed_weights` field.
    pub min_allowed_weights: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The decoded `max_weights_limit` field.
    pub max_weights_limit: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The decoded `tempo` field.
    pub tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized gap before `min_difficulty`.
    pub padding_before_min_difficulty: [u8; 4],
    /// The decoded `min_difficulty` field.
    pub min_difficulty: SpWeightsWeightV2WeightRefTime,
    /// The decoded `max_difficulty` field.
    pub max_difficulty: SpWeightsWeightV2WeightRefTime,
    /// The decoded `weights_version` field.
    pub weights_version: SpWeightsWeightV2WeightRefTime,
    /// The decoded `weights_rate_limit` field.
    pub weights_rate_limit: SpWeightsWeightV2WeightRefTime,
    /// The decoded `adjustment_interval` field.
    pub adjustment_interval: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized gap before `activity_cutoff`.
    pub padding_before_activity_cutoff: [u8; 6],
    /// The decoded `activity_cutoff` field.
    pub activity_cutoff: SpWeightsWeightV2WeightRefTime,
    /// The decoded `registration_allowed` field.
    pub registration_allowed: u8,
    /// The initialized gap before `target_regs_per_interval`.
    pub padding_before_target_regs_per_interval: [u8; 1],
    /// The decoded `target_regs_per_interval` field.
    pub target_regs_per_interval: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized gap before `min_burn`.
    pub padding_before_min_burn: [u8; 4],
    /// The decoded `min_burn` field.
    pub min_burn: PalletContractsWasmCodeDeposit,
    /// The decoded `max_burn` field.
    pub max_burn: PalletContractsWasmCodeDeposit,
    /// The decoded `bonds_moving_avg` field.
    pub bonds_moving_avg: SpWeightsWeightV2WeightRefTime,
    /// The decoded `max_regs_per_block` field.
    pub max_regs_per_block: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized gap before `serving_rate_limit`.
    pub padding_before_serving_rate_limit: [u8; 6],
    /// The decoded `serving_rate_limit` field.
    pub serving_rate_limit: SpWeightsWeightV2WeightRefTime,
    /// The decoded `max_validators` field.
    pub max_validators: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized gap before `adjustment_alpha`.
    pub padding_before_adjustment_alpha: [u8; 6],
    /// The decoded `adjustment_alpha` field.
    pub adjustment_alpha: SpWeightsWeightV2WeightRefTime,
    /// The decoded `difficulty` field.
    pub difficulty: SpWeightsWeightV2WeightRefTime,
    /// The decoded `commit_reveal_period` field.
    pub commit_reveal_period: SpWeightsWeightV2WeightRefTime,
    /// The decoded `commit_reveal_weights_enabled` field.
    pub commit_reveal_weights_enabled: u8,
    /// The initialized gap before `alpha_high`.
    pub padding_before_alpha_high: [u8; 1],
    /// The decoded `alpha_high` field.
    pub alpha_high: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The decoded `alpha_low` field.
    pub alpha_low: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The decoded `liquid_alpha_enabled` field.
    pub liquid_alpha_enabled: u8,
    /// The initialized alignment bytes at the end of the record.
    pub tail_padding: [u8; 1],
}

const _: () = {
    assert!(
        size_of::<SubnetHyperparams>() == 152 && align_of::<SubnetHyperparams>() == 8,
        "the frozen C size and alignment"
    );
    assert!(core::mem::offset_of!(SubnetHyperparams, rho) == 0, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetHyperparams, kappa) == 2, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetHyperparams, immunity_period) == 4, "the frozen C offset");
    assert!(
        core::mem::offset_of!(SubnetHyperparams, min_allowed_weights) == 6,
        "the frozen C offset"
    );
    assert!(
        core::mem::offset_of!(SubnetHyperparams, max_weights_limit) == 8,
        "the frozen C offset"
    );
    assert!(core::mem::offset_of!(SubnetHyperparams, tempo) == 10, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetHyperparams, min_difficulty) == 16, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetHyperparams, max_difficulty) == 24, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetHyperparams, weights_version) == 32, "the frozen C offset");
    assert!(
        core::mem::offset_of!(SubnetHyperparams, weights_rate_limit) == 40,
        "the frozen C offset"
    );
    assert!(
        core::mem::offset_of!(SubnetHyperparams, adjustment_interval) == 48,
        "the frozen C offset"
    );
    assert!(core::mem::offset_of!(SubnetHyperparams, activity_cutoff) == 56, "the frozen C offset");
    assert!(
        core::mem::offset_of!(SubnetHyperparams, registration_allowed) == 64,
        "the frozen C offset"
    );
    assert!(
        core::mem::offset_of!(SubnetHyperparams, target_regs_per_interval) == 66,
        "the frozen C offset"
    );
    assert!(core::mem::offset_of!(SubnetHyperparams, min_burn) == 72, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetHyperparams, max_burn) == 80, "the frozen C offset");
    assert!(
        core::mem::offset_of!(SubnetHyperparams, bonds_moving_avg) == 88,
        "the frozen C offset"
    );
    assert!(
        core::mem::offset_of!(SubnetHyperparams, max_regs_per_block) == 96,
        "the frozen C offset"
    );
    assert!(
        core::mem::offset_of!(SubnetHyperparams, serving_rate_limit) == 104,
        "the frozen C offset"
    );
    assert!(core::mem::offset_of!(SubnetHyperparams, max_validators) == 112, "the frozen C offset");
    assert!(
        core::mem::offset_of!(SubnetHyperparams, adjustment_alpha) == 120,
        "the frozen C offset"
    );
    assert!(core::mem::offset_of!(SubnetHyperparams, difficulty) == 128, "the frozen C offset");
    assert!(
        core::mem::offset_of!(SubnetHyperparams, commit_reveal_period) == 136,
        "the frozen C offset"
    );
    assert!(
        core::mem::offset_of!(SubnetHyperparams, commit_reveal_weights_enabled) == 144,
        "the frozen C offset"
    );
    assert!(core::mem::offset_of!(SubnetHyperparams, alpha_high) == 146, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetHyperparams, alpha_low) == 148, "the frozen C offset");
    assert!(
        core::mem::offset_of!(SubnetHyperparams, liquid_alpha_enabled) == 150,
        "the frozen C offset"
    );
};

impl From<subnet_hyperparams::SubnetHyperparams> for SubnetHyperparams {
    fn from(value: subnet_hyperparams::SubnetHyperparams) -> Self {
        Self {
            rho: PalletSubtensorRpcInfoNeuronInfoNeuronUid { value: value.rho },
            kappa: PalletSubtensorRpcInfoNeuronInfoNeuronUid { value: value.kappa },
            immunity_period: PalletSubtensorRpcInfoNeuronInfoNeuronUid {
                value: value.immunity_period,
            },
            min_allowed_weights: PalletSubtensorRpcInfoNeuronInfoNeuronUid {
                value: value.min_allowed_weights,
            },
            max_weights_limit: PalletSubtensorRpcInfoNeuronInfoNeuronUid {
                value: value.max_weights_limit,
            },
            tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid { value: value.tempo },
            padding_before_min_difficulty: [0; 4],
            min_difficulty: SpWeightsWeightV2WeightRefTime { value: value.min_difficulty },
            max_difficulty: SpWeightsWeightV2WeightRefTime { value: value.max_difficulty },
            weights_version: SpWeightsWeightV2WeightRefTime { value: value.weights_version },
            weights_rate_limit: SpWeightsWeightV2WeightRefTime { value: value.weights_rate_limit },
            adjustment_interval: PalletSubtensorRpcInfoNeuronInfoNeuronUid {
                value: value.adjustment_interval,
            },
            padding_before_activity_cutoff: [0; 6],
            activity_cutoff: SpWeightsWeightV2WeightRefTime { value: value.activity_cutoff },
            registration_allowed: value.registration_allowed,
            padding_before_target_regs_per_interval: [0; 1],
            target_regs_per_interval: PalletSubtensorRpcInfoNeuronInfoNeuronUid {
                value: value.target_regs_per_interval,
            },
            padding_before_min_burn: [0; 4],
            min_burn: PalletContractsWasmCodeDeposit { value: value.min_burn },
            max_burn: PalletContractsWasmCodeDeposit { value: value.max_burn },
            bonds_moving_avg: SpWeightsWeightV2WeightRefTime { value: value.bonds_moving_avg },
            max_regs_per_block: PalletSubtensorRpcInfoNeuronInfoNeuronUid {
                value: value.max_regs_per_block,
            },
            padding_before_serving_rate_limit: [0; 6],
            serving_rate_limit: SpWeightsWeightV2WeightRefTime { value: value.serving_rate_limit },
            max_validators: PalletSubtensorRpcInfoNeuronInfoNeuronUid {
                value: value.max_validators,
            },
            padding_before_adjustment_alpha: [0; 6],
            adjustment_alpha: SpWeightsWeightV2WeightRefTime { value: value.adjustment_alpha },
            difficulty: SpWeightsWeightV2WeightRefTime { value: value.difficulty },
            commit_reveal_period: SpWeightsWeightV2WeightRefTime {
                value: value.commit_reveal_period,
            },
            commit_reveal_weights_enabled: value.commit_reveal_weights_enabled,
            padding_before_alpha_high: [0; 1],
            alpha_high: PalletSubtensorRpcInfoNeuronInfoNeuronUid { value: value.alpha_high },
            alpha_low: PalletSubtensorRpcInfoNeuronInfoNeuronUid { value: value.alpha_low },
            liquid_alpha_enabled: value.liquid_alpha_enabled,
            tail_padding: [0; 1],
        }
    }
}
