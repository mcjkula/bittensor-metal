//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_3`.

use crate::fixed::{self, DecodeError};
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.Metagraph.group_3`.
#[derive(Debug, Clone, Copy)]
pub struct Group3 {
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
    /// The `serving_rate_limit` field of this event.
    pub serving_rate_limit: SpWeightsWeightV2WeightRefTime,
    /// The `commit_reveal_weights_enabled` field of this event.
    pub commit_reveal_weights_enabled: u8,
    /// The `commit_reveal_period` field of this event.
    pub commit_reveal_period: SpWeightsWeightV2WeightRefTime,
    /// The `liquid_alpha_enabled` field of this event.
    pub liquid_alpha_enabled: u8,
    /// The `alpha_high` field of this event.
    pub alpha_high: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `alpha_low` field of this event.
    pub alpha_low: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
}

impl Group3 {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (max_difficulty, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (min_burn, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (max_burn, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (adjustment_alpha, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (adjustment_interval, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (target_regs_per_interval, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (max_regs_per_block, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (serving_rate_limit, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (commit_reveal_weights_enabled, rest) = fixed::boolean(rest)?;
        let (commit_reveal_period, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (liquid_alpha_enabled, rest) = fixed::boolean(rest)?;
        let (alpha_high, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (alpha_low, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
