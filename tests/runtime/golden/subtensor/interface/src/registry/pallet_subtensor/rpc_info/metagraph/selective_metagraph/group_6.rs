//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_6`.

use crate::fixed::DecodeError;
use crate::registry::variants::pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::{
    self, OptionKind,
};

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_6`.
#[derive(Debug, Clone, Copy)]
pub struct Group6<'input> {
    /// The `collateral_min` field of this event.
    pub collateral_min: OptionKind<'input>,
    /// The `collateral_earned` field of this event.
    pub collateral_earned: OptionKind<'input>,
}

impl<'input> Group6<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (collateral_min, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::read(rest)?;
        let (collateral_earned, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::read(rest)?;
        Ok((Self { collateral_min, collateral_earned }, rest))
    }
}
