//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_4`.

use crate::fixed::DecodeError;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;
use crate::sequence::{
    pallet_subtensor_rpc_info_metagraph_metagraph_axons,
    pallet_subtensor_rpc_info_metagraph_metagraph_dividends,
    pallet_subtensor_rpc_info_metagraph_metagraph_emission,
    pallet_subtensor_rpc_info_metagraph_metagraph_identities,
    pallet_subtensor_rpc_info_metagraph_metagraph_last_update,
    pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score, subtensor_module_active,
    subtensor_module_staking_hotkeys,
};

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.Metagraph.group_4`.
#[derive(Debug, Clone, Copy)]
pub struct Group4<'input> {
    /// The `bonds_moving_avg` field of this event.
    pub bonds_moving_avg: SpWeightsWeightV2WeightRefTime,
    /// The `hotkeys` field of this event.
    pub hotkeys: subtensor_module_staking_hotkeys::Cursor<'input>,
    /// The `coldkeys` field of this event.
    pub coldkeys: subtensor_module_staking_hotkeys::Cursor<'input>,
    /// The `identities` field of this event.
    pub identities: pallet_subtensor_rpc_info_metagraph_metagraph_identities::Cursor<'input>,
    /// The `axons` field of this event.
    pub axons: pallet_subtensor_rpc_info_metagraph_metagraph_axons::Cursor<'input>,
    /// The `active` field of this event.
    pub active: subtensor_module_active::Cursor<'input>,
    /// The `validator_permit` field of this event.
    pub validator_permit: subtensor_module_active::Cursor<'input>,
    /// The `pruning_score` field of this event.
    pub pruning_score: pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score::Cursor<'input>,
    /// The `last_update` field of this event.
    pub last_update: pallet_subtensor_rpc_info_metagraph_metagraph_last_update::Cursor<'input>,
    /// The `emission` field of this event.
    pub emission: pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor<'input>,
    /// The `dividends` field of this event.
    pub dividends: pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor<'input>,
    /// The `incentives` field of this event.
    pub incentives: pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor<'input>,
    /// The `consensus` field of this event.
    pub consensus: pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor<'input>,
}

impl<'input> Group4<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (bonds_moving_avg, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (hotkeys, rest) = subtensor_module_staking_hotkeys::Cursor::read_event(rest)?;
        let (coldkeys, rest) = subtensor_module_staking_hotkeys::Cursor::read_event(rest)?;
        let (identities, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_identities::Cursor::read_event(rest)?;
        let (axons, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_axons::Cursor::read_event(rest)?;
        let (active, rest) = subtensor_module_active::Cursor::read_event(rest)?;
        let (validator_permit, rest) = subtensor_module_active::Cursor::read_event(rest)?;
        let (pruning_score, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score::Cursor::read_event(rest)?;
        let (last_update, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_last_update::Cursor::read_event(rest)?;
        let (emission, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event(rest)?;
        let (dividends, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor::read_event(rest)?;
        let (incentives, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor::read_event(rest)?;
        let (consensus, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor::read_event(rest)?;
        Ok((
            Self {
                bonds_moving_avg,
                hotkeys,
                coldkeys,
                identities,
                axons,
                active,
                validator_permit,
                pruning_score,
                last_update,
                emission,
                dividends,
                incentives,
                consensus,
            },
            rest,
        ))
    }
}
