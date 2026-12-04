//! The types of the scale-info module
//! `pallet_subtensor::rpc_info::metagraph::selective_metagraph`.

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_0::Group0;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_1::Group1;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_2::Group2;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_3::Group3;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_4::Group4;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_5::Group5;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_6::Group6;

pub mod group_0;
pub mod group_1;
pub mod group_2;
pub mod group_3;
pub mod group_4;
pub mod group_5;
pub mod group_6;

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph`.
#[derive(Debug, Clone, Copy)]
pub struct SelectiveMetagraph<'input> {
    /// The `group_0` field of this event.
    pub group_0: Group0<'input>,
    /// The `group_1` field of this event.
    pub group_1: Group1,
    /// The `group_2` field of this event.
    pub group_2: Group2,
    /// The `group_3` field of this event.
    pub group_3: Group3,
    /// The `group_4` field of this event.
    pub group_4: Group4<'input>,
    /// The `group_5` field of this event.
    pub group_5: Group5<'input>,
    /// The `group_6` field of this event.
    pub group_6: Group6<'input>,
}

impl<'input> SelectiveMetagraph<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (group_0, rest) = Group0::read(rest)?;
        let (group_1, rest) = Group1::read(rest)?;
        let (group_2, rest) = Group2::read(rest)?;
        let (group_3, rest) = Group3::read(rest)?;
        let (group_4, rest) = Group4::read(rest)?;
        let (group_5, rest) = Group5::read(rest)?;
        let (group_6, rest) = Group6::read(rest)?;
        Ok((Self { group_0, group_1, group_2, group_3, group_4, group_5, group_6 }, rest))
    }
}
