//! The type `pallet_subtensor.rpc_info.gamma_info.GammaDepositInfo`.

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::pallet::gamma_deposit;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The decoded fields of `pallet_subtensor.rpc_info.gamma_info.GammaDepositInfo`.
#[derive(Debug, Clone, Copy)]
pub struct GammaDeposit {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `deposit` field of this event.
    pub deposit: gamma_deposit::GammaDeposit,
    /// The `spendable` field of this event.
    pub spendable: GammaBalance,
}

impl GammaDeposit {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (netuid, rest) = NetUid::decode(rest)?;
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (deposit, rest) = gamma_deposit::GammaDeposit::read(rest)?;
        let (spendable, rest) = GammaBalance::decode(rest)?;
        Ok((Self { netuid, hotkey, deposit, spendable }, rest))
    }
}
