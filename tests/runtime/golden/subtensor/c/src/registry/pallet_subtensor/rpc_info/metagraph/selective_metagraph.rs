//! The types of the scale-info module
//! `pallet_subtensor::rpc_info::metagraph::selective_metagraph`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::SelectiveMetagraph;

use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_0::Group0Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_1::Group1Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_2::Group2Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_3::Group3Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_4::Group4Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_5::Group5Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_6::Group6Record;

pub mod group_0;
pub mod group_1;
pub mod group_2;
pub mod group_3;
pub mod group_4;
pub mod group_5;
pub mod group_6;

/// The fixed C fields of the `SelectiveMetagraphRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SelectiveMetagraphRecord {
    /// The `group_0` field of this event.
    pub group_0: Group0Record,
    /// The `group_1` field of this event.
    pub group_1: Group1Record,
    /// The `group_2` field of this event.
    pub group_2: Group2Record,
    /// The `group_3` field of this event.
    pub group_3: Group3Record,
    /// The `group_4` field of this event.
    pub group_4: Group4Record,
    /// The `group_5` field of this event.
    pub group_5: Group5Record,
    /// The `group_6` field of this event.
    pub group_6: Group6Record,
}

const _: () = assert!(
    size_of::<SelectiveMetagraphRecord>() == if size_of::<usize>() == 4 { 1440 } else { 2256 }
        && align_of::<SelectiveMetagraphRecord>() == 8,
    "the initialized payload"
);

impl From<SelectiveMetagraph<'_>> for SelectiveMetagraphRecord {
    fn from(decoded: SelectiveMetagraph<'_>) -> Self {
        let SelectiveMetagraph { group_0, group_1, group_2, group_3, group_4, group_5, group_6 } =
            decoded;
        Self {
            group_0: Group0Record::from(group_0),
            group_1: Group1Record::from(group_1),
            group_2: Group2Record::from(group_2),
            group_3: Group3Record::from(group_3),
            group_4: Group4Record::from(group_4),
            group_5: Group5Record::from(group_5),
            group_6: Group6Record::from(group_6),
        }
    }
}
