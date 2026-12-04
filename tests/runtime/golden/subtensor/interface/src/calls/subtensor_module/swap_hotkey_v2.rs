//! The call `SubtensorModule::swap_hotkey_v2`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::swap_hotkey_v2` in its pallet.
pub const CALL_INDEX: u8 = 72;

/// The input of the arguments of the call `SubtensorModule::swap_hotkey_v2`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `new_hotkey`, of type `sp_core::crypto::AccountId32`.
    pub new_hotkey: AccountId32,
    /// The field `netuid`, of type `Option`.
    pub netuid: Option<NetUid>,
    /// The field `keep_stake`, of type `bool`.
    pub keep_stake: u8,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        match self.netuid {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, NetUid::ENCODED_BYTES)?;
            }
        }
        let _: bool = input::check_bool(self.keep_stake)?;
        size = input::add(size, 1)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.hotkey.encode_into(rest).map_err(input::short)?;
        rest = self.new_hotkey.encode_into(rest).map_err(input::short)?;
        match self.netuid {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = input::write_scalar(self.keep_stake, rest)?;
        Ok(rest)
    }
}
