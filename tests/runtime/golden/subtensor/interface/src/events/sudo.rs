//! The events of the `Sudo` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::{self, ResultKind};

/// The events of the `Sudo` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `Sudid` variant.
    Sudid {
        /// The `sudo_result` field of this event.
        sudo_result: ResultKind,
    },
    /// The upstream `KeyChanged` variant.
    KeyChanged {
        /// The `old` field of this event.
        old: Option<AccountId32>,
        /// The `new` field of this event.
        new: AccountId32,
    },
    /// The upstream `KeyRemoved` variant.
    KeyRemoved,
    /// The upstream `SudoAsDone` variant.
    SudoAsDone {
        /// The `sudo_result` field of this event.
        sudo_result: ResultKind,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (sudo_result, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
            Ok((Event::Sudid { sudo_result }, rest))
        }
        1 => {
            let (old, rest) = account_id32::read_optional(rest)?;
            let (new, rest) = AccountId32::decode(rest)?;
            Ok((Event::KeyChanged { old, new }, rest))
        }
        2 => Ok((Event::KeyRemoved, rest)),
        3 => {
            let (sudo_result, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
            Ok((Event::SudoAsDone { sudo_result }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
