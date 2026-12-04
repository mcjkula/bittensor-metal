//! The type `pallet_subtensor.rpc_info.gamma_info.GammaDepositInfo`.

use runtime_interface::registry::pallet_subtensor::rpc_info::gamma_info::gamma_deposit::GammaDeposit;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::registry::pallet_subtensor::pallet::gamma_deposit;

/// The fixed C fields of the `GammaDepositRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GammaDepositRecord {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `deposit`.
    pub padding_deposit: [u8; 6],
    /// The `deposit` field of this event.
    pub deposit: gamma_deposit::GammaDepositRecord,
    /// The `spendable` field of this event.
    pub spendable: GammaBalance,
}

const _: () = assert!(
    size_of::<GammaDepositRecord>() == 120 && align_of::<GammaDepositRecord>() == 8,
    "the initialized payload"
);

impl From<GammaDeposit> for GammaDepositRecord {
    fn from(decoded: GammaDeposit) -> Self {
        let GammaDeposit { netuid, hotkey, deposit, spendable } = decoded;
        Self {
            netuid,
            hotkey,
            padding_deposit: [0; 6],
            deposit: gamma_deposit::GammaDepositRecord::from(deposit),
            spendable,
        }
    }
}
