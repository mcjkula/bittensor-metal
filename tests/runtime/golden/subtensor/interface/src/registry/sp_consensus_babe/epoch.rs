//! The type `sp_consensus_babe.Epoch`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_babe::babe_epoch_configuration::BabeEpochConfiguration;
use crate::registry::sp_consensus_slots::slot::Slot;
use crate::sequence::sp_consensus_babe_babe_configuration_authorities::Cursor;

/// The decoded fields of `sp_consensus_babe.Epoch`.
#[derive(Debug, Clone, Copy)]
pub struct Epoch<'input> {
    /// The `epoch_index` field of this event.
    pub epoch_index: u64,
    /// The `start_slot` field of this event.
    pub start_slot: Slot,
    /// The `duration` field of this event.
    pub duration: u64,
    /// The `authorities` field of this event.
    pub authorities: Cursor<'input>,
    /// The `randomness` field of this event.
    pub randomness: [u8; 32],
    /// The `config` field of this event.
    pub config: BabeEpochConfiguration,
}

impl<'input> Epoch<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (epoch_index, rest) = fixed::scalar::<u64>(rest)?;
        let (start_slot, rest) = Slot::decode(rest)?;
        let (duration, rest) = fixed::scalar::<u64>(rest)?;
        let (authorities, rest) = Cursor::read_event(rest)?;
        let (randomness, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
        let (config, rest) = BabeEpochConfiguration::read(rest)?;
        Ok((Self { epoch_index, start_slot, duration, authorities, randomness, config }, rest))
    }
}
