//! The type `DelegateInfoRuntimeApi.get_delegates`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::pallet_subtensor_rpc_info_delegate_info_delegate_nominators_item_field1::Cursor;

/// The decoded fields of `DelegateInfoRuntimeApi.get_delegates`.
#[derive(Debug, Clone, Copy)]
pub struct PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItem<'input> {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: Cursor<'input>,
}

impl<'input> PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = Cursor::read_event(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
