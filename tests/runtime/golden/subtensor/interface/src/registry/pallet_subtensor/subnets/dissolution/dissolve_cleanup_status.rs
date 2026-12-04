//! The type `pallet_subtensor.subnets.dissolution.DissolveCleanupStatus`.

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::subnets::dissolution::dissolve_cleanup_phase::DissolveCleanupPhase;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::{
    pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha,
    subtensor_module_alpha_v2_map_last_key,
};

/// The decoded fields of `pallet_subtensor.subnets.dissolution.DissolveCleanupStatus`.
#[derive(Debug, Clone, Copy)]
pub struct DissolveCleanupStatus<'input> {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `phase` field of this event.
    pub phase: DissolveCleanupPhase,
    /// The `last_key` field of this event.
    pub last_key: subtensor_module_alpha_v2_map_last_key::OptionKind<'input>,
    /// The `subnet_total_alpha_value` field of this event.
    pub subnet_total_alpha_value:
        pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::OptionKind,
    /// The `subnet_distributed_tao` field of this event.
    pub subnet_distributed_tao:
        pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::OptionKind,
}

impl<'input> DissolveCleanupStatus<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (netuid, rest) = NetUid::decode(rest)?;
        let (phase, rest) = DissolveCleanupPhase::read(rest)?;
        let (last_key, rest) = subtensor_module_alpha_v2_map_last_key::read(rest)?;
        let (subnet_total_alpha_value, rest) =
            pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::read(
                rest,
            )?;
        let (subnet_distributed_tao, rest) =
            pallet_subtensor_subnets_dissolution_dissolve_cleanup_status_subnet_total_alpha::read(
                rest,
            )?;
        Ok((
            Self { netuid, phase, last_key, subnet_total_alpha_value, subnet_distributed_tao },
            rest,
        ))
    }
}
