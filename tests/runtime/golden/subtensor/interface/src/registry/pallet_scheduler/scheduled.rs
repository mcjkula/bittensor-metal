//! The type `pallet_scheduler.Scheduled`.

use crate::fixed::{self, DecodeError};
use crate::registry::frame_support::preimages::bounded::{self, Bounded};
use crate::registry::node_subtensor_runtime::origin_caller::{self, OriginCaller};
use crate::registry::variants::{
    pallet_scheduler_pallet_event_dispatched_id, pallet_scheduler_scheduled_maybe_periodic,
};

/// The decoded fields of `pallet_scheduler.Scheduled`.
#[derive(Debug, Clone, Copy)]
pub struct Scheduled<'input> {
    /// The `maybe_id` field of this event.
    pub maybe_id: pallet_scheduler_pallet_event_dispatched_id::OptionKind,
    /// The `priority` field of this event.
    pub priority: u8,
    /// The `call` field of this event.
    pub call: Bounded<'input>,
    /// The `maybe_periodic` field of this event.
    pub maybe_periodic: pallet_scheduler_scheduled_maybe_periodic::OptionKind,
    /// The `origin` field of this event.
    pub origin: OriginCaller,
}

impl<'input> Scheduled<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (maybe_id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
        let (priority, rest) = fixed::scalar::<u8>(rest)?;
        let (call, rest) = bounded::read(rest)?;
        let (maybe_periodic, rest) = pallet_scheduler_scheduled_maybe_periodic::read(rest)?;
        let (origin, rest) = origin_caller::read(rest)?;
        Ok((Self { maybe_id, priority, call, maybe_periodic, origin }, rest))
    }
}
