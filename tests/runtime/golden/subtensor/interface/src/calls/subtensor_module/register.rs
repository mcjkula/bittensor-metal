//! The call `SubtensorModule::register`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::register` in its pallet.
pub const CALL_INDEX: u8 = 6;

/// The input of the arguments of the call `SubtensorModule::register`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `block_number`, of type `u64`.
    pub block_number: u64,
    /// The field `nonce`, of type `u64`.
    pub nonce: u64,
    /// The field `work`, of type `Vec<u8>`.
    pub work: &'input [u8],
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `coldkey`, of type `sp_core::crypto::AccountId32`.
    pub coldkey: AccountId32,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, 8)?;
        size = input::add(size, 8)?;
        size = input::add(size, input::elements_len(self.work.len(), 1)?)?;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = input::write_scalar(self.block_number, rest)?;
        rest = input::write_scalar(self.nonce, rest)?;
        rest = input::write_prefix(self.work.len(), rest)?;
        rest = input::write_bytes(self.work, rest)?;
        rest = self.hotkey.encode_into(rest).map_err(input::short)?;
        rest = self.coldkey.encode_into(rest).map_err(input::short)?;
        Ok(rest)
    }
}
