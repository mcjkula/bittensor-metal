//! The events of the `Utility` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_runtime::dispatch_error::{self, DispatchError};
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::{self, ResultKind};

/// The events of the `Utility` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `BatchInterrupted` variant.
    BatchInterrupted {
        /// The `index` field of this event.
        index: u32,
        /// The `error` field of this event.
        error: DispatchError,
    },
    /// The upstream `BatchCompleted` variant.
    BatchCompleted,
    /// The upstream `BatchCompletedWithErrors` variant.
    BatchCompletedWithErrors,
    /// The upstream `ItemCompleted` variant.
    ItemCompleted,
    /// The upstream `ItemFailed` variant.
    ItemFailed {
        /// The `error` field of this event.
        error: DispatchError,
    },
    /// The upstream `DispatchedAs` variant.
    DispatchedAs {
        /// The `result` field of this event.
        result: ResultKind,
    },
    /// The upstream `IfElseMainSuccess` variant.
    IfElseMainSuccess,
    /// The upstream `IfElseFallbackCalled` variant.
    IfElseFallbackCalled {
        /// The `main_error` field of this event.
        main_error: DispatchError,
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
            let (index, rest) = fixed::scalar::<u32>(rest)?;
            let (error, rest) = dispatch_error::read(rest)?;
            Ok((Event::BatchInterrupted { index, error }, rest))
        }
        1 => Ok((Event::BatchCompleted, rest)),
        2 => Ok((Event::BatchCompletedWithErrors, rest)),
        3 => Ok((Event::ItemCompleted, rest)),
        4 => {
            let (error, rest) = dispatch_error::read(rest)?;
            Ok((Event::ItemFailed { error }, rest))
        }
        5 => {
            let (result, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
            Ok((Event::DispatchedAs { result }, rest))
        }
        6 => Ok((Event::IfElseMainSuccess, rest)),
        7 => {
            let (main_error, rest) = dispatch_error::read(rest)?;
            Ok((Event::IfElseFallbackCalled { main_error }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
