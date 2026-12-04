//! The type `pallet_subtensor.pallet.GammaDeposit`.

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::pallet::gamma_daily_spend_cap::{self, GammaDailySpendCap};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;

/// The decoded fields of `pallet_subtensor.pallet.GammaDeposit`.
#[derive(Debug, Clone, Copy)]
pub struct GammaDeposit {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `balance` field of this event.
    pub balance: GammaBalance,
    /// The `daily_spend_cap` field of this event.
    pub daily_spend_cap: Option<GammaDailySpendCap>,
}

impl GammaDeposit {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (coldkey, rest) = AccountId32::decode(rest)?;
        let (balance, rest) = GammaBalance::decode(rest)?;
        let (daily_spend_cap, rest) = gamma_daily_spend_cap::read_optional(rest)?;
        Ok((Self { coldkey, balance, daily_spend_cap }, rest))
    }
}
