//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_3`.

use crate::fixed::DecodeError;
use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo,
};

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_3`.
#[derive(Debug, Clone, Copy)]
pub struct Group3 {
    /// The `max_difficulty` field of this event.
    pub max_difficulty:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `min_burn` field of this event.
    pub min_burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKind,
    /// The `max_burn` field of this event.
    pub max_burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKind,
    /// The `adjustment_alpha` field of this event.
    pub adjustment_alpha:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `adjustment_interval` field of this event.
    pub adjustment_interval:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `target_regs_per_interval` field of this event.
    pub target_regs_per_interval:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `max_regs_per_block` field of this event.
    pub max_regs_per_block:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `serving_rate_limit` field of this event.
    pub serving_rate_limit:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `commit_reveal_weights_enabled` field of this event.
    pub commit_reveal_weights_enabled:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKind,
    /// The `commit_reveal_period` field of this event.
    pub commit_reveal_period:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `liquid_alpha_enabled` field of this event.
    pub liquid_alpha_enabled:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKind,
    /// The `alpha_high` field of this event.
    pub alpha_high: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `alpha_low` field of this event.
    pub alpha_low: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
}

impl Group3 {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (max_difficulty, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (min_burn, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::read(rest)?;
        let (max_burn, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::read(rest)?;
        let (adjustment_alpha, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (adjustment_interval, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (target_regs_per_interval, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (max_regs_per_block, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (serving_rate_limit, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (commit_reveal_weights_enabled, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::read(
                rest,
            )?;
        let (commit_reveal_period, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (liquid_alpha_enabled, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::read(
                rest,
            )?;
        let (alpha_high, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (alpha_low, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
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
