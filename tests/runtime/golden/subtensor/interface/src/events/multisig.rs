//! The events of the `Multisig` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_multisig::timepoint::Timepoint;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::{self, ResultKind};

/// The events of the `Multisig` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `NewMultisig` variant.
    NewMultisig {
        /// The `approving` field of this event.
        approving: AccountId32,
        /// The `multisig` field of this event.
        multisig: AccountId32,
        /// The `call_hash` field of this event.
        call_hash: [u8; 32],
    },
    /// The upstream `MultisigApproval` variant.
    MultisigApproval {
        /// The `approving` field of this event.
        approving: AccountId32,
        /// The `timepoint` field of this event.
        timepoint: Timepoint,
        /// The `multisig` field of this event.
        multisig: AccountId32,
        /// The `call_hash` field of this event.
        call_hash: [u8; 32],
    },
    /// The upstream `MultisigExecuted` variant.
    MultisigExecuted {
        /// The `approving` field of this event.
        approving: AccountId32,
        /// The `timepoint` field of this event.
        timepoint: Timepoint,
        /// The `multisig` field of this event.
        multisig: AccountId32,
        /// The `call_hash` field of this event.
        call_hash: [u8; 32],
        /// The `result` field of this event.
        result: ResultKind,
    },
    /// The upstream `MultisigCancelled` variant.
    MultisigCancelled {
        /// The `cancelling` field of this event.
        cancelling: AccountId32,
        /// The `timepoint` field of this event.
        timepoint: Timepoint,
        /// The `multisig` field of this event.
        multisig: AccountId32,
        /// The `call_hash` field of this event.
        call_hash: [u8; 32],
    },
    /// The upstream `DepositPoked` variant.
    DepositPoked {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `call_hash` field of this event.
        call_hash: [u8; 32],
        /// The `old_deposit` field of this event.
        old_deposit: TaoBalance,
        /// The `new_deposit` field of this event.
        new_deposit: TaoBalance,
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
            let (approving, rest) = AccountId32::decode(rest)?;
            let (multisig, rest) = AccountId32::decode(rest)?;
            let (call_hash, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
            Ok((Event::NewMultisig { approving, multisig, call_hash }, rest))
        }
        1 => {
            let (approving, rest) = AccountId32::decode(rest)?;
            let (timepoint, rest) = Timepoint::decode(rest)?;
            let (multisig, rest) = AccountId32::decode(rest)?;
            let (call_hash, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
            Ok((Event::MultisigApproval { approving, timepoint, multisig, call_hash }, rest))
        }
        2 => {
            let (approving, rest) = AccountId32::decode(rest)?;
            let (timepoint, rest) = Timepoint::decode(rest)?;
            let (multisig, rest) = AccountId32::decode(rest)?;
            let (call_hash, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
            let (result, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
            Ok((
                Event::MultisigExecuted { approving, timepoint, multisig, call_hash, result },
                rest,
            ))
        }
        3 => {
            let (cancelling, rest) = AccountId32::decode(rest)?;
            let (timepoint, rest) = Timepoint::decode(rest)?;
            let (multisig, rest) = AccountId32::decode(rest)?;
            let (call_hash, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
            Ok((Event::MultisigCancelled { cancelling, timepoint, multisig, call_hash }, rest))
        }
        4 => {
            let (who, rest) = AccountId32::decode(rest)?;
            let (call_hash, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
            let (old_deposit, rest) = TaoBalance::decode(rest)?;
            let (new_deposit, rest) = TaoBalance::decode(rest)?;
            Ok((Event::DepositPoked { who, call_hash, old_deposit, new_deposit }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
