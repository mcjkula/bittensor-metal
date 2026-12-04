//! The events of the `Grandpa` pallet.

use crate::fixed::{self, DecodeError};
use crate::sequence::pallet_grandpa_pallet_event_view_new_authorities_authority_set::Cursor;

/// The events of the `Grandpa` pallet.
#[derive(Debug, Clone, Copy)]
pub enum Event<'input> {
    /// The upstream `NewAuthorities` variant.
    NewAuthorities {
        /// The `authority_set` field of this event.
        authority_set: Cursor<'input>,
    },
    /// The upstream `Paused` variant.
    Paused,
    /// The upstream `Resumed` variant.
    Resumed,
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event<'_>, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (authority_set, rest) = Cursor::read_event(rest)?;
            Ok((Event::NewAuthorities { authority_set }, rest))
        }
        1 => Ok((Event::Paused, rest)),
        2 => Ok((Event::Resumed, rest)),
        _ => Err(DecodeError::InvalidTag),
    }
}
