//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_2`.

use crate::fixed::DecodeError;
use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo,
};

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_2`.
#[derive(Debug, Clone, Copy)]
pub struct Group2 {
    /// The `weights_version` field of this event.
    pub weights_version:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `weights_rate_limit` field of this event.
    pub weights_rate_limit:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `activity_cutoff` field of this event.
    pub activity_cutoff:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `max_validators` field of this event.
    pub max_validators: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `num_uids` field of this event.
    pub num_uids: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `max_uids` field of this event.
    pub max_uids: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `burn` field of this event.
    pub burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKind,
    /// The `difficulty` field of this event.
    pub difficulty:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `registration_allowed` field of this event.
    pub registration_allowed:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKind,
    /// The `pow_registration_allowed` field of this event.
    pub pow_registration_allowed:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKind,
    /// The `immunity_period` field of this event.
    pub immunity_period: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `min_difficulty` field of this event.
    pub min_difficulty:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
}

impl Group2 {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (weights_version, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (weights_rate_limit, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (activity_cutoff, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (max_validators, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (num_uids, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (max_uids, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (burn, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::read(rest)?;
        let (difficulty, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (registration_allowed, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::read(
                rest,
            )?;
        let (pow_registration_allowed, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::read(
                rest,
            )?;
        let (immunity_period, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (min_difficulty, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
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
