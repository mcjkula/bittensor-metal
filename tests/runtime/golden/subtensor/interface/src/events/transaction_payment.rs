//! The events of the `TransactionPayment` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The SCALE event tags of `TransactionPayment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `TransactionFeePaid` variant.
    TransactionFeePaid = 0,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::TransactionFeePaid,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
/// The events of the `TransactionPayment` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Event {
    /// The event variant.
    pub kind: Kind,
    /// The initialized bytes before the aligned event fields.
    pub padding: [u8; 7],
    /// The `who` field of the selected event.
    pub who: AccountId32,
    /// The `actual_fee` field of the selected event.
    pub actual_fee: TaoBalance,
    /// The `tip` field of the selected event.
    pub tip: TaoBalance,
}

const _: () = assert!(
    size_of::<Event>() == 56 && align_of::<Event>() == 8,
    "the tag and the common C payload"
);

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads one event from the front of the SCALE encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (kind, rest) = Kind::read(input)?;
    let (who, rest) = AccountId32::decode(rest)?;
    let (actual_fee, rest) = TaoBalance::decode(rest)?;
    let (tip, rest) = TaoBalance::decode(rest)?;
    Ok((Event { kind, padding: [0; 7], who, actual_fee, tip }, rest))
}
