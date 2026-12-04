//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_4`.

use crate::fixed::DecodeError;
use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_active,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_axons,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_identities,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score,
};

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_4`.
#[derive(Debug, Clone, Copy)]
pub struct Group4<'input> {
    /// The `bonds_moving_avg` field of this event.
    pub bonds_moving_avg:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `hotkeys` field of this event.
    pub hotkeys:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::OptionKind<'input>,
    /// The `coldkeys` field of this event.
    pub coldkeys:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::OptionKind<'input>,
    /// The `identities` field of this event.
    pub identities:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_identities::OptionKind<'input>,
    /// The `axons` field of this event.
    pub axons: pallet_subtensor_rpc_info_metagraph_selective_metagraph_axons::OptionKind<'input>,
    /// The `active` field of this event.
    pub active: pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::OptionKind<'input>,
    /// The `validator_permit` field of this event.
    pub validator_permit:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::OptionKind<'input>,
    /// The `pruning_score` field of this event.
    pub pruning_score:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKind<'input>,
    /// The `last_update` field of this event.
    pub last_update:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::OptionKind<'input>,
    /// The `emission` field of this event.
    pub emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKind<'input>,
    /// The `dividends` field of this event.
    pub dividends:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKind<'input>,
    /// The `incentives` field of this event.
    pub incentives:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKind<'input>,
}

impl<'input> Group4<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (bonds_moving_avg, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (hotkeys, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::read(rest)?;
        let (coldkeys, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::read(rest)?;
        let (identities, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_identities::read(rest)?;
        let (axons, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_axons::read(rest)?;
        let (active, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::read(rest)?;
        let (validator_permit, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::read(rest)?;
        let (pruning_score, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::read(rest)?;
        let (last_update, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::read(rest)?;
        let (emission, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::read(rest)?;
        let (dividends, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::read(rest)?;
        let (incentives, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::read(rest)?;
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
            },
            rest,
        ))
    }
}
