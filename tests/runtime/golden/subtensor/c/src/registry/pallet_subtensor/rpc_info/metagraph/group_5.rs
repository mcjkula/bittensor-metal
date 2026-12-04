//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_5`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::group_5::Group5;

use crate::sequence::Cursor;

/// The fixed C fields of the `Group5Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group5Record {
    /// The `trust` field of this event.
    pub trust: Cursor<738>,
    /// The `rank` field of this event.
    pub rank: Cursor<736>,
    /// The `block_at_registration` field of this event.
    pub block_at_registration: Cursor<165>,
    /// The `alpha_stake` field of this event.
    pub alpha_stake: Cursor<737>,
    /// The `tao_stake` field of this event.
    pub tao_stake: Cursor<739>,
    /// The `total_stake` field of this event.
    pub total_stake: Cursor<739>,
    /// The `tao_dividends_per_hotkey` field of this event.
    pub tao_dividends_per_hotkey: Cursor<740>,
    /// The `alpha_dividends_per_hotkey` field of this event.
    pub alpha_dividends_per_hotkey: Cursor<705>,
    /// The `collateral_locked` field of this event.
    pub collateral_locked: Cursor<737>,
    /// The `collateral_min` field of this event.
    pub collateral_min: Cursor<737>,
    /// The `collateral_earned` field of this event.
    pub collateral_earned: Cursor<737>,
}

const _: () = assert!(
    size_of::<Group5Record>() == if size_of::<usize>() == 4 { 220 } else { 440 }
        && align_of::<Group5Record>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Group5<'_>> for Group5Record {
    fn from(decoded: Group5<'_>) -> Self {
        let Group5 {
            trust,
            rank,
            block_at_registration,
            alpha_stake,
            tao_stake,
            total_stake,
            tao_dividends_per_hotkey,
            alpha_dividends_per_hotkey,
            collateral_locked,
            collateral_min,
            collateral_earned,
        } = decoded;
        Self {
            trust: Cursor::<738>::start_counted(&trust.remaining()),
            rank: Cursor::<736>::start_counted(&rank.remaining()),
            block_at_registration: Cursor::<165>::start_counted(&block_at_registration.remaining()),
            alpha_stake: Cursor::<737>::start_counted(&alpha_stake.remaining()),
            tao_stake: Cursor::<739>::start_counted(&tao_stake.remaining()),
            total_stake: Cursor::<739>::start_counted(&total_stake.remaining()),
            tao_dividends_per_hotkey: Cursor::<740>::start_counted(
                &tao_dividends_per_hotkey.remaining(),
            ),
            alpha_dividends_per_hotkey: Cursor::<705>::start_counted(
                &alpha_dividends_per_hotkey.remaining(),
            ),
            collateral_locked: Cursor::<737>::start_counted(&collateral_locked.remaining()),
            collateral_min: Cursor::<737>::start_counted(&collateral_min.remaining()),
            collateral_earned: Cursor::<737>::start_counted(&collateral_earned.remaining()),
        }
    }
}
