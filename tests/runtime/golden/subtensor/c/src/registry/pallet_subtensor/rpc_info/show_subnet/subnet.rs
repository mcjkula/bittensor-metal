//! The type `pallet_subtensor.rpc_info.show_subnet.SubnetState`.

use runtime_interface::registry::pallet_subtensor::rpc_info::show_subnet::subnet::Subnet;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;

use crate::sequence::Cursor;

/// The fixed C fields of the `SubnetRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubnetRecord {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The initialized bytes before `hotkeys`.
    pub padding_hotkeys: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `hotkeys` field of this event.
    pub hotkeys: Cursor<157>,
    /// The `coldkeys` field of this event.
    pub coldkeys: Cursor<157>,
    /// The `active` field of this event.
    pub active: Cursor<479>,
    /// The `validator_permit` field of this event.
    pub validator_permit: Cursor<479>,
    /// The `pruning_score` field of this event.
    pub pruning_score: Cursor<736>,
    /// The `last_update` field of this event.
    pub last_update: Cursor<165>,
    /// The `emission` field of this event.
    pub emission: Cursor<737>,
    /// The `dividends` field of this event.
    pub dividends: Cursor<738>,
    /// The `incentives` field of this event.
    pub incentives: Cursor<738>,
    /// The `consensus` field of this event.
    pub consensus: Cursor<738>,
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
    /// The `emission_history` field of this event.
    pub emission_history: Cursor<744>,
}

const _: () = assert!(
    size_of::<SubnetRecord>() == if size_of::<usize>() == 4 { 344 } else { 688 }
        && align_of::<SubnetRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Subnet<'_>> for SubnetRecord {
    fn from(decoded: Subnet<'_>) -> Self {
        let Subnet {
            netuid,
            hotkeys,
            coldkeys,
            active,
            validator_permit,
            pruning_score,
            last_update,
            emission,
            dividends,
            incentives,
            consensus,
            trust,
            rank,
            block_at_registration,
            alpha_stake,
            tao_stake,
            total_stake,
            emission_history,
        } = decoded;
        Self {
            netuid,
            padding_hotkeys: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            hotkeys: Cursor::<157>::start_counted(&hotkeys.remaining()),
            coldkeys: Cursor::<157>::start_counted(&coldkeys.remaining()),
            active: Cursor::<479>::start_counted(&active.remaining()),
            validator_permit: Cursor::<479>::start_counted(&validator_permit.remaining()),
            pruning_score: Cursor::<736>::start_counted(&pruning_score.remaining()),
            last_update: Cursor::<165>::start_counted(&last_update.remaining()),
            emission: Cursor::<737>::start_counted(&emission.remaining()),
            dividends: Cursor::<738>::start_counted(&dividends.remaining()),
            incentives: Cursor::<738>::start_counted(&incentives.remaining()),
            consensus: Cursor::<738>::start_counted(&consensus.remaining()),
            trust: Cursor::<738>::start_counted(&trust.remaining()),
            rank: Cursor::<736>::start_counted(&rank.remaining()),
            block_at_registration: Cursor::<165>::start_counted(&block_at_registration.remaining()),
            alpha_stake: Cursor::<737>::start_counted(&alpha_stake.remaining()),
            tao_stake: Cursor::<739>::start_counted(&tao_stake.remaining()),
            total_stake: Cursor::<739>::start_counted(&total_stake.remaining()),
            emission_history: Cursor::<744>::start_counted(&emission_history.remaining()),
        }
    }
}
