//! The events of the `MevShield` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error::{self, DispatchError};

/// The events of the `MevShield` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `EncryptedSubmitted` variant.
    EncryptedSubmitted {
        /// The `id` field of this event.
        id: h256::H256,
        /// The `who` field of this event.
        who: AccountId32,
    },
    /// The upstream `ExtrinsicStored` variant.
    ExtrinsicStored {
        /// The `index` field of this event.
        index: u32,
        /// The `who` field of this event.
        who: AccountId32,
    },
    /// The upstream `ExtrinsicDecodeFailed` variant.
    ExtrinsicDecodeFailed {
        /// The `index` field of this event.
        index: u32,
    },
    /// The upstream `ExtrinsicDispatchFailed` variant.
    ExtrinsicDispatchFailed {
        /// The `index` field of this event.
        index: u32,
        /// The `error` field of this event.
        error: DispatchError,
    },
    /// The upstream `ExtrinsicDispatched` variant.
    ExtrinsicDispatched {
        /// The `index` field of this event.
        index: u32,
    },
    /// The upstream `ExtrinsicExpired` variant.
    ExtrinsicExpired {
        /// The `index` field of this event.
        index: u32,
    },
    /// The upstream `ExtrinsicPostponed` variant.
    ExtrinsicPostponed {
        /// The `index` field of this event.
        index: u32,
    },
    /// The upstream `MaxPendingExtrinsicsNumberSet` variant.
    MaxPendingExtrinsicsNumberSet {
        /// The `value` field of this event.
        value: u32,
    },
    /// The upstream `OnInitializeWeightSet` variant.
    OnInitializeWeightSet {
        /// The `value` field of this event.
        value: u64,
    },
    /// The upstream `ExtrinsicLifetimeSet` variant.
    ExtrinsicLifetimeSet {
        /// The `value` field of this event.
        value: u32,
    },
    /// The upstream `MaxExtrinsicWeightSet` variant.
    MaxExtrinsicWeightSet {
        /// The `value` field of this event.
        value: u64,
    },
    /// The upstream `ExtrinsicWeightExceeded` variant.
    ExtrinsicWeightExceeded {
        /// The `index` field of this event.
        index: u32,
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
        10 => read_10(rest),
        11 => read_11(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `EncryptedSubmitted`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (id, rest) = h256::H256::decode(rest)?;
    let (who, rest) = AccountId32::decode(rest)?;
    Ok((Event::EncryptedSubmitted { id, who }, rest))
}

/// Reads the fields of `ExtrinsicStored`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    let (who, rest) = AccountId32::decode(rest)?;
    Ok((Event::ExtrinsicStored { index, who }, rest))
}

/// Reads the fields of `ExtrinsicDecodeFailed`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ExtrinsicDecodeFailed { index }, rest))
}

/// Reads the fields of `ExtrinsicDispatchFailed`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    let (error, rest) = dispatch_error::read(rest)?;
    Ok((Event::ExtrinsicDispatchFailed { index, error }, rest))
}

/// Reads the fields of `ExtrinsicDispatched`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ExtrinsicDispatched { index }, rest))
}

/// Reads the fields of `ExtrinsicExpired`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ExtrinsicExpired { index }, rest))
}

/// Reads the fields of `ExtrinsicPostponed`.
fn read_6(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ExtrinsicPostponed { index }, rest))
}

/// Reads the fields of `MaxPendingExtrinsicsNumberSet`.
fn read_7(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::MaxPendingExtrinsicsNumberSet { value }, rest))
}

/// Reads the fields of `OnInitializeWeightSet`.
fn read_8(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::OnInitializeWeightSet { value }, rest))
}

/// Reads the fields of `ExtrinsicLifetimeSet`.
fn read_9(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ExtrinsicLifetimeSet { value }, rest))
}

/// Reads the fields of `MaxExtrinsicWeightSet`.
fn read_10(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::MaxExtrinsicWeightSet { value }, rest))
}

/// Reads the fields of `ExtrinsicWeightExceeded`.
fn read_11(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (index, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ExtrinsicWeightExceeded { index }, rest))
}
