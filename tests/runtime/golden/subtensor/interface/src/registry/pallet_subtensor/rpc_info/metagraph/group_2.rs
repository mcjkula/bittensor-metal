//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_2`.

use crate::fixed::{self, DecodeError};
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.Metagraph.group_2`.
#[derive(Debug, Clone, Copy)]
pub struct Group2 {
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
    /// The `min_difficulty` field of this event.
    pub min_difficulty: SpWeightsWeightV2WeightRefTime,
}

impl Group2 {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (weights_version, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (weights_rate_limit, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (activity_cutoff, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (max_validators, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (num_uids, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (max_uids, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (burn, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (difficulty, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (registration_allowed, rest) = fixed::boolean(rest)?;
        let (pow_registration_allowed, rest) = fixed::boolean(rest)?;
        let (immunity_period, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (min_difficulty, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
