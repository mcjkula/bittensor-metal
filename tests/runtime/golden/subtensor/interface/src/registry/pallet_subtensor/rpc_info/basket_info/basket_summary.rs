//! The type `pallet_subtensor.rpc_info.basket_info.BasketSummary`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::pallet_subtensor_rpc_info_basket_info_basket_summary_holdings::Cursor;

/// The decoded fields of `pallet_subtensor.rpc_info.basket_info.BasketSummary`.
#[derive(Debug, Clone, Copy)]
pub struct BasketSummary<'input> {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `nav_tao` field of this event.
    pub nav_tao: TaoBalance,
    /// The `spot_nav_tao` field of this event.
    pub spot_nav_tao: TaoBalance,
    /// The `shares` field of this event.
    pub shares: u64,
    /// The `deposited_tao` field of this event.
    pub deposited_tao: TaoBalance,
    /// The `redeemed_tao` field of this event.
    pub redeemed_tao: TaoBalance,
    /// The `holdings` field of this event.
    pub holdings: Cursor<'input>,
}

impl<'input> BasketSummary<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (nav_tao, rest) = TaoBalance::decode(rest)?;
        let (spot_nav_tao, rest) = TaoBalance::decode(rest)?;
        let (shares, rest) = fixed::scalar::<u64>(rest)?;
        let (deposited_tao, rest) = TaoBalance::decode(rest)?;
        let (redeemed_tao, rest) = TaoBalance::decode(rest)?;
        let (holdings, rest) = Cursor::read_event(rest)?;
        Ok((
            Self { hotkey, nav_tao, spot_nav_tao, shares, deposited_tao, redeemed_tao, holdings },
            rest,
        ))
    }
}
