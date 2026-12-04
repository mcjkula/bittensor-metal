//! The call `SubtensorModule::transfer_gamma`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::transfer_gamma` in its pallet.
pub const CALL_INDEX: u8 = 177;

/// The input of the arguments of the call `SubtensorModule::transfer_gamma`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `destination_coldkey`, of type `sp_core::crypto::AccountId32`.
    pub destination_coldkey: AccountId32,
    /// The field `origin_hotkey`, of type `Option`.
    pub origin_hotkey: Option<AccountId32>,
    /// The field `destination_hotkey`, of type `Option`.
    pub destination_hotkey: Option<AccountId32>,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `amount`, of type `subtensor_runtime_common::currency::GammaBalance`.
    pub amount: GammaBalance,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        match self.origin_hotkey {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, AccountId32::ENCODED_BYTES)?;
            }
        }
        match self.destination_hotkey {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, AccountId32::ENCODED_BYTES)?;
            }
        }
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, GammaBalance::ENCODED_BYTES)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.destination_coldkey.encode_into(rest).map_err(input::short)?;
        match self.origin_hotkey {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        match self.destination_hotkey {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = self.amount.encode_into(rest).map_err(input::short)?;
        Ok(rest)
    }
}
