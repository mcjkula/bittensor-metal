//! The type `SubnetLease`.

use crate::fixed::{DecodeError, optional};
use crate::registry::sp_arithmetic::per_things::percent::Percent;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The decoded `SubnetLease`.
#[derive(Debug, Clone, Copy)]
pub struct SubnetLease {
    /// The decoded `beneficiary` field.
    pub beneficiary: AccountId32,
    /// The decoded `coldkey` field.
    pub coldkey: AccountId32,
    /// The decoded `hotkey` field.
    pub hotkey: AccountId32,
    /// The decoded `emissions_share` field.
    pub emissions_share: Percent,
    /// The decoded `end_block` field.
    pub end_block: Option<u32>,
    /// The decoded `netuid` field.
    pub netuid: NetUid,
    /// The decoded `cost` field.
    pub cost: TaoBalance,
}

impl SubnetLease {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_beneficiary, rest) = AccountId32::decode(rest)?;
        let (decoded_coldkey, rest) = AccountId32::decode(rest)?;
        let (decoded_hotkey, rest) = AccountId32::decode(rest)?;
        let (decoded_emissions_share, rest) = Percent::decode(rest)?;
        let (decoded_end_block, rest) = optional::read_optional_u32(rest)?;
        let (decoded_netuid, rest) = NetUid::decode(rest)?;
        let (decoded_cost, rest) = TaoBalance::decode(rest)?;
        Ok((
            Self {
                beneficiary: decoded_beneficiary,
                coldkey: decoded_coldkey,
                hotkey: decoded_hotkey,
                emissions_share: decoded_emissions_share,
                end_block: decoded_end_block,
                netuid: decoded_netuid,
                cost: decoded_cost,
            },
            rest,
        ))
    }
}
