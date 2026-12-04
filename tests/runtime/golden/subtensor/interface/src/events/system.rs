//! The events of the `System` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::frame_system::dispatch_event::DispatchEvent;
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error::{self, DispatchError};

/// The events of the `System` pallet.
#[derive(Debug, Clone, Copy)]
pub enum Event {
    /// The upstream `ExtrinsicSuccess` variant.
    ExtrinsicSuccess {
        /// The `dispatch_info` field of this event.
        dispatch_info: DispatchEvent,
    },
    /// The upstream `ExtrinsicFailed` variant.
    ExtrinsicFailed {
        /// The `dispatch_error` field of this event.
        dispatch_error: DispatchError,
        /// The `dispatch_info` field of this event.
        dispatch_info: DispatchEvent,
    },
    /// The upstream `CodeUpdated` variant.
    CodeUpdated,
    /// The upstream `NewAccount` variant.
    NewAccount {
        /// The `account` field of this event.
        account: AccountId32,
    },
    /// The upstream `KilledAccount` variant.
    KilledAccount {
        /// The `account` field of this event.
        account: AccountId32,
    },
    /// The upstream `Remarked` variant.
    Remarked {
        /// The `sender` field of this event.
        sender: AccountId32,
        /// The `hash` field of this event.
        hash: h256::H256,
    },
    /// The upstream `UpgradeAuthorized` variant.
    UpgradeAuthorized {
        /// The `code_hash` field of this event.
        code_hash: h256::H256,
        /// The `check_version` field of this event.
        check_version: u8,
    },
    /// The upstream `RejectedInvalidAuthorizedUpgrade` variant.
    RejectedInvalidAuthorizedUpgrade {
        /// The `code_hash` field of this event.
        code_hash: h256::H256,
        /// The `error` field of this event.
        error: DispatchError,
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
            let (dispatch_info, rest) = DispatchEvent::read(rest)?;
            Ok((Event::ExtrinsicSuccess { dispatch_info }, rest))
        }
        1 => {
            let (dispatch_error, rest) = dispatch_error::read(rest)?;
            let (dispatch_info, rest) = DispatchEvent::read(rest)?;
            Ok((Event::ExtrinsicFailed { dispatch_error, dispatch_info }, rest))
        }
        2 => Ok((Event::CodeUpdated, rest)),
        3 => {
            let (account, rest) = AccountId32::decode(rest)?;
            Ok((Event::NewAccount { account }, rest))
        }
        4 => {
            let (account, rest) = AccountId32::decode(rest)?;
            Ok((Event::KilledAccount { account }, rest))
        }
        5 => {
            let (sender, rest) = AccountId32::decode(rest)?;
            let (hash, rest) = h256::H256::decode(rest)?;
            Ok((Event::Remarked { sender, hash }, rest))
        }
        6 => {
            let (code_hash, rest) = h256::H256::decode(rest)?;
            let (check_version, rest) = fixed::boolean(rest)?;
            Ok((Event::UpgradeAuthorized { code_hash, check_version }, rest))
        }
        7 => {
            let (code_hash, rest) = h256::H256::decode(rest)?;
            let (error, rest) = dispatch_error::read(rest)?;
            Ok((Event::RejectedInvalidAuthorizedUpgrade { code_hash, error }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
