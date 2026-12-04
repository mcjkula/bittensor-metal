//! The type `pallet_subtensor.pallet.BetaIndexSweepOf`.

use runtime_interface::registry::pallet_subtensor::pallet::beta_index_sweep_of::BetaIndexSweepOf;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;

use crate::sequence::Cursor;

/// The fixed C fields of the `BetaIndexSweepOfRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BetaIndexSweepOfRecord {
    /// The `cursor` field of this event.
    pub cursor: Cursor<16>,
    /// The `weight_sum` field of this event.
    pub weight_sum: [u8; 16],
    /// The `rel_bag_sum` field of this event.
    pub rel_bag_sum: FixedU128,
    /// The `rel_stake_sum` field of this event.
    pub rel_stake_sum: FixedU128,
}

const _: () = assert!(
    size_of::<BetaIndexSweepOfRecord>() == if size_of::<usize>() == 4 { 68 } else { 88 }
        && align_of::<BetaIndexSweepOfRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<BetaIndexSweepOf<'_>> for BetaIndexSweepOfRecord {
    fn from(decoded: BetaIndexSweepOf<'_>) -> Self {
        let BetaIndexSweepOf { cursor, weight_sum, rel_bag_sum, rel_stake_sum } = decoded;
        Self {
            cursor: Cursor::<16>::start_counted(&cursor.remaining()),
            weight_sum,
            rel_bag_sum,
            rel_stake_sum,
        }
    }
}
