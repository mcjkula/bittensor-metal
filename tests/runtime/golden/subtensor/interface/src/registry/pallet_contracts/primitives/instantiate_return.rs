//! The type `pallet_contracts.primitives.InstantiateReturnValue`.

use crate::fixed::DecodeError;
use crate::registry::pallet_contracts::primitives::exec_return::ExecReturn;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The decoded fields of `pallet_contracts.primitives.InstantiateReturnValue`.
#[derive(Debug, Clone, Copy)]
pub struct InstantiateReturn<'input> {
    /// The `result` field of this event.
    pub result: ExecReturn<'input>,
    /// The `account_id` field of this event.
    pub account_id: AccountId32,
}

impl<'input> InstantiateReturn<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (result, rest) = ExecReturn::read(rest)?;
        let (account_id, rest) = AccountId32::decode(rest)?;
        Ok((Self { result, account_id }, rest))
    }
}
