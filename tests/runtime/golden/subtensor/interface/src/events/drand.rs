//! The events of the `Drand` pallet.

use crate::fixed::{self, DecodeError};
use crate::sequence::pallet_subtensor_pallet_event_view_subnet_emission_weights_set_weights::Cursor;

/// The events of the `Drand` pallet.
#[derive(Debug, Clone, Copy)]
pub enum Event<'input> {
    /// The upstream `BeaconConfigChanged` variant.
    BeaconConfigChanged,
    /// The upstream `NewPulse` variant.
    NewPulse {
        /// The `rounds` field of this event.
        rounds: Cursor<'input>,
    },
    /// The upstream `SetOldestStoredRound` variant.
    SetOldestStoredRound {
        /// The `value` field of this event.
        value: u64,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event<'_>, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((Event::BeaconConfigChanged, rest)),
        1 => {
            let (rounds, rest) = Cursor::read_event(rest)?;
            Ok((Event::NewPulse { rounds }, rest))
        }
        2 => {
            let (value, rest) = fixed::scalar::<u64>(rest)?;
            Ok((Event::SetOldestStoredRound { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
