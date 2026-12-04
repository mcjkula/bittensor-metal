//! The type `sp_consensus_babe.Epoch`.

use runtime_interface::registry::sp_consensus_babe::epoch::Epoch;
use runtime_interface::registry::sp_consensus_slots::slot::Slot;

use crate::registry::sp_consensus_babe::babe_epoch_configuration::BabeEpochConfigurationRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `EpochRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EpochRecord {
    /// The `epoch_index` field of this event.
    pub epoch_index: u64,
    /// The `start_slot` field of this event.
    pub start_slot: Slot,
    /// The `duration` field of this event.
    pub duration: u64,
    /// The `authorities` field of this event.
    pub authorities: Cursor<833>,
    /// The `randomness` field of this event.
    pub randomness: [u8; 32],
    /// The initialized bytes before `config`.
    pub padding_config: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `config` field of this event.
    pub config: BabeEpochConfigurationRecord,
}

const _: () = assert!(
    size_of::<EpochRecord>() == if size_of::<usize>() == 4 { 104 } else { 120 }
        && align_of::<EpochRecord>() == 8,
    "the initialized payload"
);

impl From<Epoch<'_>> for EpochRecord {
    fn from(decoded: Epoch<'_>) -> Self {
        let Epoch { epoch_index, start_slot, duration, authorities, randomness, config } = decoded;
        Self {
            epoch_index,
            start_slot,
            duration,
            authorities: Cursor::<833>::start_counted(&authorities.remaining()),
            randomness,
            padding_config: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            config: BabeEpochConfigurationRecord::from(config),
        }
    }
}
