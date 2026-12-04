//! The type `pallet_subtensor.subnets.dissolution.DissolveCleanupStatus`.

use runtime_interface::registry::pallet_subtensor::subnets::dissolution::dissolve_cleanup_phase::DissolveCleanupPhase;
use runtime_interface::registry::pallet_subtensor::subnets::dissolution::dissolve_cleanup_status::DissolveCleanupStatus;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::registry::variants::{
    pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha,
    subtensor_module_alpha_v2_map_last_key,
};

/// The fixed C fields of the `DissolveCleanupStatusRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DissolveCleanupStatusRecord {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `phase` field of this event.
    pub phase: DissolveCleanupPhase,
    /// The initialized bytes before `last_key`.
    pub padding_last_key: [u8; if size_of::<usize>() == 4 { 1 } else { 5 }],
    /// The `last_key` field of this event.
    pub last_key: subtensor_module_alpha_v2_map_last_key::OptionKindRecord,
    /// The `subnet_total_alpha_value` field of this event.
    pub subnet_total_alpha_value: pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::OptionKindRecord,
    /// The `subnet_distributed_tao` field of this event.
    pub subnet_distributed_tao: pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
}

const _: () = assert!(
    size_of::<DissolveCleanupStatusRecord>() == if size_of::<usize>() == 4 { 64 } else { 96 }
        && align_of::<DissolveCleanupStatusRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<DissolveCleanupStatus<'_>> for DissolveCleanupStatusRecord {
    fn from(decoded: DissolveCleanupStatus<'_>) -> Self {
        let DissolveCleanupStatus {
            netuid,
            phase,
            last_key,
            subnet_total_alpha_value,
            subnet_distributed_tao,
        } = decoded;
        Self { netuid, phase, padding_last_key: [0; if size_of::<usize>() == 4 { 1 } else { 5 }], last_key: subtensor_module_alpha_v2_map_last_key::OptionKindRecord::from(last_key), subnet_total_alpha_value: pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::OptionKindRecord::from(subnet_total_alpha_value), subnet_distributed_tao: pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::OptionKindRecord::from(subnet_distributed_tao), padding: [0; if size_of::<usize>() == 4 { 2 } else { 6 }], }
    }
}
