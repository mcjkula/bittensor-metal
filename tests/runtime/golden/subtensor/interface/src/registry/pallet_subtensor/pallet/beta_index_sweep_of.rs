//! The type `pallet_subtensor.pallet.BetaIndexSweepOf`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_subtensor.pallet.BetaIndexSweepOf`.
#[derive(Debug, Clone, Copy)]
pub struct BetaIndexSweepOf<'input> {
    /// The `cursor` field of this event.
    pub cursor: Cursor<'input>,
    /// The `weight_sum` field of this event.
    pub weight_sum: [u8; 16],
    /// The `rel_bag_sum` field of this event.
    pub rel_bag_sum: FixedU128,
    /// The `rel_stake_sum` field of this event.
    pub rel_stake_sum: FixedU128,
}

impl<'input> BetaIndexSweepOf<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (cursor, rest) = Cursor::read_event(rest)?;
        let (weight_sum, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        let (rel_bag_sum, rest) = FixedU128::decode(rest)?;
        let (rel_stake_sum, rest) = FixedU128::decode(rest)?;
        Ok((Self { cursor, weight_sum, rel_bag_sum, rel_stake_sum }, rest))
    }
}
