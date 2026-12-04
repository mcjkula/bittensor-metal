//! The events of the `Scheduler` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::variants::pallet_scheduler_pallet_event_dispatched_id::{self, OptionKind};
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::{self, ResultKind};

/// The events of the `Scheduler` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `Scheduled` variant.
    Scheduled {
        /// The `when` field of this event.
        when: u32,
        /// The `index` field of this event.
        index: u32,
    },
    /// The upstream `Canceled` variant.
    Canceled {
        /// The `when` field of this event.
        when: u32,
        /// The `index` field of this event.
        index: u32,
    },
    /// The upstream `Dispatched` variant.
    Dispatched {
        /// The `task` field of this event.
        task: [u32; 2],
        /// The `id` field of this event.
        id: OptionKind,
        /// The `result` field of this event.
        result: ResultKind,
    },
    /// The upstream `RetrySet` variant.
    RetrySet {
        /// The `task` field of this event.
        task: [u32; 2],
        /// The `id` field of this event.
        id: OptionKind,
        /// The `period` field of this event.
        period: u32,
        /// The `retries` field of this event.
        retries: u8,
    },
    /// The upstream `RetryCancelled` variant.
    RetryCancelled {
        /// The `task` field of this event.
        task: [u32; 2],
        /// The `id` field of this event.
        id: OptionKind,
    },
    /// The upstream `CallUnavailable` variant.
    CallUnavailable {
        /// The `task` field of this event.
        task: [u32; 2],
        /// The `id` field of this event.
        id: OptionKind,
    },
    /// The upstream `PeriodicFailed` variant.
    PeriodicFailed {
        /// The `task` field of this event.
        task: [u32; 2],
        /// The `id` field of this event.
        id: OptionKind,
    },
    /// The upstream `RetryFailed` variant.
    RetryFailed {
        /// The `task` field of this event.
        task: [u32; 2],
        /// The `id` field of this event.
        id: OptionKind,
    },
    /// The upstream `PermanentlyOverweight` variant.
    PermanentlyOverweight {
        /// The `task` field of this event.
        task: [u32; 2],
        /// The `id` field of this event.
        id: OptionKind,
    },
    /// The upstream `AgendaIncomplete` variant.
    AgendaIncomplete {
        /// The `when` field of this event.
        when: u32,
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
        0 => read_0(rest),
        1 => read_1(rest),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        6 => read_6(rest),
        7 => read_7(rest),
        8 => read_8(rest),
        9 => read_9(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Scheduled`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (when, rest) = fixed::scalar::<u32>(rest)?;
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::Scheduled { when, index }, rest))
}

/// Reads the fields of `Canceled`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (when, rest) = fixed::scalar::<u32>(rest)?;
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::Canceled { when, index }, rest))
}

/// Reads the fields of `Dispatched`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (task, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
    let (id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
    let (result, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
    Ok((Event::Dispatched { task, id, result }, rest))
}

/// Reads the fields of `RetrySet`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (task, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
    let (id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
    let (period, rest) = fixed::scalar::<u32>(rest)?;
    let (retries, rest) = fixed::scalar::<u8>(rest)?;
    Ok((Event::RetrySet { task, id, period, retries }, rest))
}

/// Reads the fields of `RetryCancelled`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (task, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
    let (id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
    Ok((Event::RetryCancelled { task, id }, rest))
}

/// Reads the fields of `CallUnavailable`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (task, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
    let (id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
    Ok((Event::CallUnavailable { task, id }, rest))
}

/// Reads the fields of `PeriodicFailed`.
fn read_6(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (task, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
    let (id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
    Ok((Event::PeriodicFailed { task, id }, rest))
}

/// Reads the fields of `RetryFailed`.
fn read_7(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (task, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
    let (id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
    Ok((Event::RetryFailed { task, id }, rest))
}

/// Reads the fields of `PermanentlyOverweight`.
fn read_8(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (task, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
    let (id, rest) = pallet_scheduler_pallet_event_dispatched_id::read(rest)?;
    Ok((Event::PermanentlyOverweight { task, id }, rest))
}

/// Reads the fields of `AgendaIncomplete`.
fn read_9(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (when, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::AgendaIncomplete { when }, rest))
}
