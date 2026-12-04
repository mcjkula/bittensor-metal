//! The events of the `Preimage` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;

/// The SCALE event tags of `Preimage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `Noted` variant.
    Noted = 0,
    /// The upstream `Requested` variant.
    Requested = 1,
    /// The upstream `Cleared` variant.
    Cleared = 2,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Noted,
            1 => Self::Requested,
            2 => Self::Cleared,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
/// The events of the `Preimage` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Event {
    /// The event variant.
    pub kind: Kind,
    /// The `hash` field of the selected event.
    pub hash: h256::H256,
}

const _: () = assert!(
    size_of::<Event>() == 33 && align_of::<Event>() == 1,
    "the tag and the common C payload"
);

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads one event from the front of the SCALE encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (kind, rest) = Kind::read(input)?;
    let (hash, rest) = h256::H256::decode(rest)?;
    Ok((Event { kind, hash }, rest))
}
