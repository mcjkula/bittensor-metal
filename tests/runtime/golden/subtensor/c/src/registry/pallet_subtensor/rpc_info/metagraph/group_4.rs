//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_4`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::group_4::Group4;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::sequence::Cursor;

/// The fixed C fields of the `Group4Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group4Record {
    /// The `bonds_moving_avg` field of this event.
    pub bonds_moving_avg: SpWeightsWeightV2WeightRefTime,
    /// The `hotkeys` field of this event.
    pub hotkeys: Cursor<157>,
    /// The `coldkeys` field of this event.
    pub coldkeys: Cursor<157>,
    /// The `identities` field of this event.
    pub identities: Cursor<733>,
    /// The `axons` field of this event.
    pub axons: Cursor<735>,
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
}

const _: () = assert!(
    size_of::<Group4Record>() == if size_of::<usize>() == 4 { 248 } else { 488 }
        && align_of::<Group4Record>() == 8,
    "the initialized payload"
);

impl From<Group4<'_>> for Group4Record {
    fn from(decoded: Group4<'_>) -> Self {
        let Group4 {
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
        } = decoded;
        Self {
            bonds_moving_avg,
            hotkeys: Cursor::<157>::start_counted(&hotkeys.remaining()),
            coldkeys: Cursor::<157>::start_counted(&coldkeys.remaining()),
            identities: Cursor::<733>::start_counted(&identities.remaining()),
            axons: Cursor::<735>::start_counted(&axons.remaining()),
            active: Cursor::<479>::start_counted(&active.remaining()),
            validator_permit: Cursor::<479>::start_counted(&validator_permit.remaining()),
            pruning_score: Cursor::<736>::start_counted(&pruning_score.remaining()),
            last_update: Cursor::<165>::start_counted(&last_update.remaining()),
            emission: Cursor::<737>::start_counted(&emission.remaining()),
            dividends: Cursor::<738>::start_counted(&dividends.remaining()),
            incentives: Cursor::<738>::start_counted(&incentives.remaining()),
            consensus: Cursor::<738>::start_counted(&consensus.remaining()),
        }
    }
}
