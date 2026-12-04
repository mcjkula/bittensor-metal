//! The events of the `HashedAccounts` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The SCALE event tags of `HashedAccounts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `Registered` variant.
    Registered = 0,
    /// The upstream `RegisteredMlDsa` variant.
    RegisteredMlDsa = 2,
    /// The upstream `DerivedProtected` variant.
    DerivedProtected = 4,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Registered,
            2 => Self::RegisteredMlDsa,
            4 => Self::DerivedProtected,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
/// The events of the `HashedAccounts` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Event {
    /// The event variant.
    pub kind: Kind,
    /// The initialized bytes before the aligned event fields.
    pub padding: [u8; 7],
    /// The `account` field of the selected event.
    pub account: AccountId32,
    /// The `sponsor` field of the selected event.
    pub sponsor: AccountId32,
    /// The `deposit` field of the selected event.
    pub deposit: TaoBalance,
}

const _: () = assert!(
    size_of::<Event>() == 80 && align_of::<Event>() == 8,
    "the tag and the common C payload"
);

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads one event from the front of the SCALE encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (kind, rest) = Kind::read(input)?;
    let (account, rest) = AccountId32::decode(rest)?;
    let (sponsor, rest) = AccountId32::decode(rest)?;
    let (deposit, rest) = TaoBalance::decode(rest)?;
    Ok((Event { kind, padding: [0; 7], account, sponsor, deposit }, rest))
}
