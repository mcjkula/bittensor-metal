//! The type `sp_consensus_babe.BabeConfiguration`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_babe::allowed_slots::AllowedSlots;
use crate::sequence::sp_consensus_babe_babe_configuration_authorities::Cursor;

/// The decoded fields of `sp_consensus_babe.BabeConfiguration`.
#[derive(Debug, Clone, Copy)]
pub struct BabeConfiguration<'input> {
    /// The `slot_duration` field of this event.
    pub slot_duration: u64,
    /// The `epoch_length` field of this event.
    pub epoch_length: u64,
    /// The `c` field of this event.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub c: [u64; 2],
    /// The `authorities` field of this event.
    pub authorities: Cursor<'input>,
    /// The `randomness` field of this event.
    pub randomness: [u8; 32],
    /// The `allowed_slots` field of this event.
    pub allowed_slots: AllowedSlots,
}

impl<'input> BabeConfiguration<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (slot_duration, rest) = fixed::scalar::<u64>(rest)?;
        let (epoch_length, rest) = fixed::scalar::<u64>(rest)?;
        #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
        let (c, rest) = fixed::array(rest, fixed::scalar::<u64>, [0; 2])?;
        let (authorities, rest) = Cursor::read_event(rest)?;
        let (randomness, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
        let (allowed_slots, rest) = AllowedSlots::read(rest)?;
        Ok((Self { slot_duration, epoch_length, c, authorities, randomness, allowed_slots }, rest))
    }
}
