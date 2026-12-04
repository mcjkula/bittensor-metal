//! The type `sp_consensus_babe.BabeEpochConfiguration`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_babe::allowed_slots::AllowedSlots;

/// The decoded fields of `sp_consensus_babe.BabeEpochConfiguration`.
#[derive(Debug, Clone, Copy)]
pub struct BabeEpochConfiguration {
    /// The `c` field of this event.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub c: [u64; 2],
    /// The `allowed_slots` field of this event.
    pub allowed_slots: AllowedSlots,
}

impl BabeEpochConfiguration {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
        let (c, rest) = fixed::array(rest, fixed::scalar::<u64>, [0; 2])?;
        let (allowed_slots, rest) = AllowedSlots::read(rest)?;
        Ok((Self { c, allowed_slots }, rest))
    }
}
