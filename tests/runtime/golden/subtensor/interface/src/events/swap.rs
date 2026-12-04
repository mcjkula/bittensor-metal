//! The events of the `Swap` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The SCALE event tags of `Swap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `FeeRateSet` variant.
    FeeRateSet = 0,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::FeeRateSet,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
/// The events of the `Swap` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Event {
    /// The event variant.
    pub kind: Kind,
    /// The initialized bytes before the aligned event fields.
    pub padding: [u8; 1],
    /// The `netuid` field of the selected event.
    pub netuid: NetUid,
    /// The `rate` field of the selected event.
    pub rate: u16,
}

const _: () = assert!(
    size_of::<Event>() == 6 && align_of::<Event>() == 2,
    "the tag and the common C payload"
);

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads one event from the front of the SCALE encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (kind, rest) = Kind::read(input)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (rate, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event { kind, padding: [0; 1], netuid, rate }, rest))
}
