//! The type `pallet_grandpa.StoredPendingChange`.

use runtime_interface::registry::pallet_grandpa::stored_pending_change::StoredPendingChange;

use crate::registry::variants::pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `StoredPendingChangeRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StoredPendingChangeRecord {
    /// The `scheduled_at` field of this event.
    pub scheduled_at: u32,
    /// The `delay` field of this event.
    pub delay: u32,
    /// The `next_authorities` field of this event.
    pub next_authorities: Cursor<35>,
    /// The `forced` field of this event.
    pub forced: OptionKindRecord,
}

const _: () = assert!(
    size_of::<StoredPendingChangeRecord>() == if size_of::<usize>() == 4 { 36 } else { 56 }
        && align_of::<StoredPendingChangeRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<StoredPendingChange<'_>> for StoredPendingChangeRecord {
    fn from(decoded: StoredPendingChange<'_>) -> Self {
        let StoredPendingChange { scheduled_at, delay, next_authorities, forced } = decoded;
        Self {
            scheduled_at,
            delay,
            next_authorities: Cursor::<35>::start_counted(&next_authorities.remaining()),
            forced: OptionKindRecord::from(forced),
        }
    }
}
