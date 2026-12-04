//! The types of the scale-info module `pallet_subtensor::rpc_info::metagraph`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::Metagraph;

use crate::registry::pallet_subtensor::rpc_info::metagraph::group_0::Group0Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::group_1::Group1Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::group_2::Group2Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::group_3::Group3Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::group_4::Group4Record;
use crate::registry::pallet_subtensor::rpc_info::metagraph::group_5::Group5Record;

pub mod group_0;
pub mod group_1;
pub mod group_2;
pub mod group_3;
pub mod group_4;
pub mod group_5;
pub mod selective_metagraph;

/// The fixed C fields of the `MetagraphRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MetagraphRecord {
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
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<MetagraphRecord>() == if size_of::<usize>() == 4 { 1032 } else { 1696 }
        && align_of::<MetagraphRecord>() == 8,
    "the initialized payload"
);

impl From<Metagraph<'_>> for MetagraphRecord {
    fn from(decoded: Metagraph<'_>) -> Self {
        let Metagraph { group_0, group_1, group_2, group_3, group_4, group_5 } = decoded;
        Self {
            group_0: Group0Record::from(group_0),
            group_1: Group1Record::from(group_1),
            group_2: Group2Record::from(group_2),
            group_3: Group3Record::from(group_3),
            group_4: Group4Record::from(group_4),
            group_5: Group5Record::from(group_5),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
