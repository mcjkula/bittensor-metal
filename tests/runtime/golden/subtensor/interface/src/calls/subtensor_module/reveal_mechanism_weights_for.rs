//! The call `SubtensorModule::reveal_mechanism_weights_for`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::reveal_mechanism_weights_for` in its pallet.
pub const CALL_INDEX: u8 = 173;

/// The input of the arguments of the call `SubtensorModule::reveal_mechanism_weights_for`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `uids`, of type `Vec<u16>`.
    pub uids: &'input [u16],
    /// The field `values`, of type `Vec<u16>`.
    pub values: &'input [u16],
    /// The field `salt`, of type `Vec<u16>`.
    pub salt: &'input [u16],
    /// The field `version_key`, of type `u64`.
    pub version_key: u64,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, MechId::ENCODED_BYTES)?;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, input::elements_len(self.uids.len(), 2)?)?;
        size = input::add(size, input::elements_len(self.values.len(), 2)?)?;
        size = input::add(size, input::elements_len(self.salt.len(), 2)?)?;
        size = input::add(size, 8)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = self.mecid.encode_into(rest).map_err(input::short)?;
        rest = self.hotkey.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.uids.len(), rest)?;
        for value0 in self.uids {
            rest = input::write_scalar(*value0, rest)?;
        }
        rest = input::write_prefix(self.values.len(), rest)?;
        for value0 in self.values {
            rest = input::write_scalar(*value0, rest)?;
        }
        rest = input::write_prefix(self.salt.len(), rest)?;
        for value0 in self.salt {
            rest = input::write_scalar(*value0, rest)?;
        }
        rest = input::write_scalar(self.version_key, rest)?;
        Ok(rest)
    }
}
