//! The type `pallet_grandpa.StoredPendingChange`.

use crate::fixed::{self, DecodeError};
use crate::registry::variants::pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::{self, OptionKind};
use crate::sequence::pallet_grandpa_pallet_event_view_new_authorities_authority_set::Cursor;

/// The decoded fields of `pallet_grandpa.StoredPendingChange`.
#[derive(Debug, Clone, Copy)]
pub struct StoredPendingChange<'input> {
    /// The `scheduled_at` field of this event.
    pub scheduled_at: u32,
    /// The `delay` field of this event.
    pub delay: u32,
    /// The `next_authorities` field of this event.
    pub next_authorities: Cursor<'input>,
    /// The `forced` field of this event.
    pub forced: OptionKind,
}

impl<'input> StoredPendingChange<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (scheduled_at, rest) = fixed::scalar::<u32>(rest)?;
        let (delay, rest) = fixed::scalar::<u32>(rest)?;
        let (next_authorities, rest) = Cursor::read_event(rest)?;
        let (forced, rest) =
            pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::read(rest)?;
        Ok((Self { scheduled_at, delay, next_authorities, forced }, rest))
    }
}
