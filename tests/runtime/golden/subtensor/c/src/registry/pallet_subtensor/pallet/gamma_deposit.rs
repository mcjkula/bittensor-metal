//! The type `pallet_subtensor.pallet.GammaDeposit`.

use runtime_interface::registry::pallet_subtensor::pallet::gamma_deposit::GammaDeposit;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;

use crate::registry::pallet_subtensor::pallet::gamma_daily_spend_cap::OptionalGammaDailySpendCap;

/// The fixed C fields of the `GammaDepositRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GammaDepositRecord {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `balance` field of this event.
    pub balance: GammaBalance,
    /// The `daily_spend_cap` field of this event.
    pub daily_spend_cap: OptionalGammaDailySpendCap,
}

const _: () = assert!(
    size_of::<GammaDepositRecord>() == 72 && align_of::<GammaDepositRecord>() == 8,
    "the initialized payload"
);

impl From<GammaDeposit> for GammaDepositRecord {
    fn from(decoded: GammaDeposit) -> Self {
        let GammaDeposit { coldkey, balance, daily_spend_cap } = decoded;
        Self {
            coldkey,
            balance,
            daily_spend_cap: OptionalGammaDailySpendCap::from(daily_spend_cap),
        }
    }
}
