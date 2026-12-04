//! The C layout `BittensorMetalNodeSubtensorPalletSubtensorPalletGammaDeposit`.

use runtime_interface::registry::pallet_subtensor::pallet::gamma_deposit;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;

use crate::registry::pallet_subtensor::pallet::gamma_daily_spend_cap::OptionalGammaDailySpendCap;

/// The frozen C layout `BittensorMetalNodeSubtensorPalletSubtensorPalletGammaDeposit`.
#[repr(C)]
pub struct GammaDeposit {
    /// The decoded `coldkey` field.
    pub coldkey: AccountId32,
    /// The decoded `balance` field.
    pub balance: GammaBalance,
    /// The decoded `daily_spend_cap` field.
    pub daily_spend_cap: OptionalGammaDailySpendCap,
}

const _: () = {
    assert!(
        size_of::<GammaDeposit>() == 72 && align_of::<GammaDeposit>() == 8,
        "the frozen C size and alignment"
    );
    assert!(core::mem::offset_of!(GammaDeposit, coldkey) == 0, "the frozen C offset");
    assert!(core::mem::offset_of!(GammaDeposit, balance) == 32, "the frozen C offset");
    assert!(core::mem::offset_of!(GammaDeposit, daily_spend_cap) == 40, "the frozen C offset");
};

impl From<gamma_deposit::GammaDeposit> for GammaDeposit {
    fn from(value: gamma_deposit::GammaDeposit) -> Self {
        Self {
            coldkey: value.coldkey,
            balance: value.balance,
            daily_spend_cap: OptionalGammaDailySpendCap::from(value.daily_spend_cap),
        }
    }
}
