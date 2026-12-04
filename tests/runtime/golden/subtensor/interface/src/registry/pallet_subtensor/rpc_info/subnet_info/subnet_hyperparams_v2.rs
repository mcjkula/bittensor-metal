//! The type `SubnetHyperparamsV2`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_i64::FixedI64;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The decoded `SubnetHyperparamsV2`.
#[derive(Debug, Clone, Copy)]
pub struct SubnetHyperparamsV2 {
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
    /// The decoded `alpha_sigmoid_steepness` field.
    pub alpha_sigmoid_steepness: FixedI64,
    /// The decoded `yuma_version` field.
    pub yuma_version: u16,
    /// The decoded `subnet_is_active` field.
    pub subnet_is_active: u8,
    /// The decoded `transfers_enabled` field.
    pub transfers_enabled: u8,
    /// The decoded `bonds_reset_enabled` field.
    pub bonds_reset_enabled: u8,
    /// The decoded `user_liquidity_enabled` field.
    pub user_liquidity_enabled: u8,
}

impl SubnetHyperparamsV2 {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let read_rho = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode;
        let read_min_difficulty = SpWeightsWeightV2WeightRefTime::decode;
        let read_registration_allowed = fixed::boolean;
        let read_min_burn = PalletContractsWasmCodeDeposit::decode;
        let read_alpha_sigmoid_steepness = FixedI64::decode;
        let mut rest = input;
        let value = Self {
            rho: fixed::read_field(&mut rest, read_rho)?.value,
            kappa: fixed::read_field(&mut rest, read_rho)?.value,
            immunity_period: fixed::read_field(&mut rest, read_rho)?.value,
            min_allowed_weights: fixed::read_field(&mut rest, read_rho)?.value,
            max_weights_limit: fixed::read_field(&mut rest, read_rho)?.value,
            tempo: fixed::read_field(&mut rest, read_rho)?.value,
            min_difficulty: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            max_difficulty: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            weights_version: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            weights_rate_limit: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            adjustment_interval: fixed::read_field(&mut rest, read_rho)?.value,
            activity_cutoff: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            registration_allowed: fixed::read_field(&mut rest, read_registration_allowed)?,
            target_regs_per_interval: fixed::read_field(&mut rest, read_rho)?.value,
            min_burn: fixed::read_field(&mut rest, read_min_burn)?.value,
            max_burn: fixed::read_field(&mut rest, read_min_burn)?.value,
            bonds_moving_avg: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            max_regs_per_block: fixed::read_field(&mut rest, read_rho)?.value,
            serving_rate_limit: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            max_validators: fixed::read_field(&mut rest, read_rho)?.value,
            adjustment_alpha: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            difficulty: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            commit_reveal_period: fixed::read_field(&mut rest, read_min_difficulty)?.value,
            commit_reveal_weights_enabled: fixed::read_field(&mut rest, read_registration_allowed)?,
            alpha_high: fixed::read_field(&mut rest, read_rho)?.value,
            alpha_low: fixed::read_field(&mut rest, read_rho)?.value,
            liquid_alpha_enabled: fixed::read_field(&mut rest, read_registration_allowed)?,
            alpha_sigmoid_steepness: fixed::read_field(&mut rest, read_alpha_sigmoid_steepness)?,
            yuma_version: fixed::read_field(&mut rest, read_rho)?.value,
            subnet_is_active: fixed::read_field(&mut rest, read_registration_allowed)?,
            transfers_enabled: fixed::read_field(&mut rest, read_registration_allowed)?,
            bonds_reset_enabled: fixed::read_field(&mut rest, read_registration_allowed)?,
            user_liquidity_enabled: fixed::read_field(&mut rest, read_registration_allowed)?,
        };
        Ok((value, rest))
    }
}
