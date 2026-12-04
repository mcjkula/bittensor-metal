//! The type `sp_consensus_babe.BabeConfiguration`.

use runtime_interface::registry::sp_consensus_babe::allowed_slots::AllowedSlots;
use runtime_interface::registry::sp_consensus_babe::babe_configuration::BabeConfiguration;

use crate::sequence::Cursor;

/// The fixed C fields of the `BabeConfigurationRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BabeConfigurationRecord {
    /// The `slot_duration` field of this event.
    pub slot_duration: u64,
    /// The `epoch_length` field of this event.
    pub epoch_length: u64,
    /// The `c` field of this event.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub c: [u64; 2],
    /// The `authorities` field of this event.
    pub authorities: Cursor<833>,
    /// The `randomness` field of this event.
    pub randomness: [u8; 32],
    /// The `allowed_slots` field of this event.
    pub allowed_slots: AllowedSlots,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
}

const _: () = assert!(
    size_of::<BabeConfigurationRecord>() == if size_of::<usize>() == 4 { 88 } else { 112 }
        && align_of::<BabeConfigurationRecord>() == 8,
    "the initialized payload"
);

impl From<BabeConfiguration<'_>> for BabeConfigurationRecord {
    fn from(decoded: BabeConfiguration<'_>) -> Self {
        #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
        let BabeConfiguration {
            slot_duration,
            epoch_length,
            c,
            authorities,
            randomness,
            allowed_slots,
        } = decoded;
        Self {
            slot_duration,
            epoch_length,
            c,
            authorities: Cursor::<833>::start_counted(&authorities.remaining()),
            randomness,
            allowed_slots,
            padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
        }
    }
}
