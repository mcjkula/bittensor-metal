//! The type `pallet_multisig.Multisig`.

use crate::fixed::DecodeError;
use crate::registry::pallet_multisig::timepoint::Timepoint;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::subtensor_module_staking_hotkeys::Cursor;

/// The decoded fields of `pallet_multisig.Multisig`.
#[derive(Debug, Clone, Copy)]
pub struct Multisig<'input> {
    /// The `when` field of this event.
    pub when: Timepoint,
    /// The `deposit` field of this event.
    pub deposit: TaoBalance,
    /// The `depositor` field of this event.
    pub depositor: AccountId32,
    /// The `approvals` field of this event.
    pub approvals: Cursor<'input>,
}

impl<'input> Multisig<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (when, rest) = Timepoint::decode(rest)?;
        let (deposit, rest) = TaoBalance::decode(rest)?;
        let (depositor, rest) = AccountId32::decode(rest)?;
        let (approvals, rest) = Cursor::read_event(rest)?;
        Ok((Self { when, deposit, depositor, approvals }, rest))
    }
}
