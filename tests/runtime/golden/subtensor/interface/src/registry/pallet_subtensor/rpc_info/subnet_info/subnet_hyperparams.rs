//! The type `SubnetHyperparams`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The decoded `SubnetHyperparams`.
#[derive(Debug, Clone, Copy)]
pub struct SubnetHyperparams {
    /// The decoded `rho` field.
    pub rho: u16,
    /// The decoded `kappa` field.
    pub kappa: u16,
    /// The decoded `immunity_period` field.
    pub immunity_period: u16,
    /// The decoded `min_allowed_weights` field.
    pub min_allowed_weights: u16,
    /// The decoded `max_weights_limit` field.
    pub max_weights_limit: u16,
    /// The decoded `tempo` field.
    pub tempo: u16,
    /// The decoded `min_difficulty` field.
    pub min_difficulty: u64,
    /// The decoded `max_difficulty` field.
    pub max_difficulty: u64,
    /// The decoded `weights_version` field.
    pub weights_version: u64,
    /// The decoded `weights_rate_limit` field.
    pub weights_rate_limit: u64,
    /// The decoded `adjustment_interval` field.
    pub adjustment_interval: u16,
    /// The decoded `activity_cutoff` field.
    pub activity_cutoff: u64,
    /// The decoded `registration_allowed` field.
    pub registration_allowed: u8,
    /// The decoded `target_regs_per_interval` field.
    pub target_regs_per_interval: u16,
    /// The decoded `min_burn` field.
    pub min_burn: TaoBalance,
    /// The decoded `max_burn` field.
    pub max_burn: TaoBalance,
    /// The decoded `bonds_moving_avg` field.
    pub bonds_moving_avg: u64,
    /// The decoded `max_regs_per_block` field.
    pub max_regs_per_block: u16,
    /// The decoded `serving_rate_limit` field.
    pub serving_rate_limit: u64,
    /// The decoded `max_validators` field.
    pub max_validators: u16,
    /// The decoded `adjustment_alpha` field.
    pub adjustment_alpha: u64,
    /// The decoded `difficulty` field.
    pub difficulty: u64,
    /// The decoded `commit_reveal_period` field.
    pub commit_reveal_period: u64,
    /// The decoded `commit_reveal_weights_enabled` field.
    pub commit_reveal_weights_enabled: u8,
    /// The decoded `alpha_high` field.
    pub alpha_high: u16,
    /// The decoded `alpha_low` field.
    pub alpha_low: u16,
    /// The decoded `liquid_alpha_enabled` field.
    pub liquid_alpha_enabled: u8,
}

impl SubnetHyperparams {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_rho, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_kappa, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_immunity_period, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_min_allowed_weights, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_max_weights_limit, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_tempo, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_min_difficulty, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_max_difficulty, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_weights_version, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_weights_rate_limit, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_adjustment_interval, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_activity_cutoff, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_registration_allowed, rest) = fixed::boolean(rest)?;
        let (decoded_target_regs_per_interval, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_min_burn, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (decoded_max_burn, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (decoded_bonds_moving_avg, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_max_regs_per_block, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_serving_rate_limit, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_max_validators, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_adjustment_alpha, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_difficulty, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_commit_reveal_period, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_commit_reveal_weights_enabled, rest) = fixed::boolean(rest)?;
        let (decoded_alpha_high, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_alpha_low, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (decoded_liquid_alpha_enabled, rest) = fixed::boolean(rest)?;
        Ok((
            Self {
                rho: decoded_rho.value,
                kappa: decoded_kappa.value,
                immunity_period: decoded_immunity_period.value,
                min_allowed_weights: decoded_min_allowed_weights.value,
                max_weights_limit: decoded_max_weights_limit.value,
                tempo: decoded_tempo.value,
                min_difficulty: decoded_min_difficulty.value,
                max_difficulty: decoded_max_difficulty.value,
                weights_version: decoded_weights_version.value,
                weights_rate_limit: decoded_weights_rate_limit.value,
                adjustment_interval: decoded_adjustment_interval.value,
                activity_cutoff: decoded_activity_cutoff.value,
                registration_allowed: decoded_registration_allowed,
                target_regs_per_interval: decoded_target_regs_per_interval.value,
                min_burn: decoded_min_burn.value,
                max_burn: decoded_max_burn.value,
                bonds_moving_avg: decoded_bonds_moving_avg.value,
                max_regs_per_block: decoded_max_regs_per_block.value,
                serving_rate_limit: decoded_serving_rate_limit.value,
                max_validators: decoded_max_validators.value,
                adjustment_alpha: decoded_adjustment_alpha.value,
                difficulty: decoded_difficulty.value,
                commit_reveal_period: decoded_commit_reveal_period.value,
                commit_reveal_weights_enabled: decoded_commit_reveal_weights_enabled,
                alpha_high: decoded_alpha_high.value,
                alpha_low: decoded_alpha_low.value,
                liquid_alpha_enabled: decoded_liquid_alpha_enabled,
            },
            rest,
        ))
    }
}
