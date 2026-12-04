//! The events of the `EVM` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::log::Log;
use crate::registry::primitive_types::h160;

/// The events of the `EVM` pallet.
#[derive(Debug, Clone, Copy)]
pub enum Event<'input> {
    /// The upstream `Log` variant.
    Log {
        /// The `log` field of this event.
        log: Log<'input>,
    },
    /// The upstream `Created` variant.
    Created {
        /// The `address` field of this event.
        address: h160::H160,
    },
    /// The upstream `CreatedFailed` variant.
    CreatedFailed {
        /// The `address` field of this event.
        address: h160::H160,
    },
    /// The upstream `Executed` variant.
    Executed {
        /// The `address` field of this event.
        address: h160::H160,
    },
    /// The upstream `ExecutedFailed` variant.
    ExecutedFailed {
        /// The `address` field of this event.
        address: h160::H160,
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
        0 => {
            let (log, rest) = Log::read(rest)?;
            Ok((Event::Log { log }, rest))
        }
        1 => {
            let (address, rest) = h160::H160::decode(rest)?;
            Ok((Event::Created { address }, rest))
        }
        2 => {
            let (address, rest) = h160::H160::decode(rest)?;
            Ok((Event::CreatedFailed { address }, rest))
        }
        3 => {
            let (address, rest) = h160::H160::decode(rest)?;
            Ok((Event::Executed { address }, rest))
        }
        4 => {
            let (address, rest) = h160::H160::decode(rest)?;
            Ok((Event::ExecutedFailed { address }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
