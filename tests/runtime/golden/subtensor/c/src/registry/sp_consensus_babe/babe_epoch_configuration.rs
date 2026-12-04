//! The type `sp_consensus_babe.BabeEpochConfiguration`.

use runtime_interface::registry::sp_consensus_babe::allowed_slots::AllowedSlots;
use runtime_interface::registry::sp_consensus_babe::babe_epoch_configuration::BabeEpochConfiguration;

/// The fixed C fields of the `BabeEpochConfigurationRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BabeEpochConfigurationRecord {
    /// The `c` field of this event.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub c: [u64; 2],
    /// The `allowed_slots` field of this event.
    pub allowed_slots: AllowedSlots,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<BabeEpochConfigurationRecord>() == 24
        && align_of::<BabeEpochConfigurationRecord>() == 8,
    "the initialized payload"
);

impl From<BabeEpochConfiguration> for BabeEpochConfigurationRecord {
    fn from(decoded: BabeEpochConfiguration) -> Self {
        #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
        let BabeEpochConfiguration { c, allowed_slots } = decoded;
        Self { c, allowed_slots, padding: [0; 7] }
    }
}
