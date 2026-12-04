//! The call `SubtensorModule::set_mech_weight_delegate`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::set_mech_weight_delegate` in its pallet.
pub const CALL_INDEX: u8 = 170;

/// The input of the arguments of the call `SubtensorModule::set_mech_weight_delegate`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `delegate`, of type `Option`.
    pub delegate: Option<AccountId32>,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, MechId::ENCODED_BYTES)?;
        match self.delegate {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, AccountId32::ENCODED_BYTES)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = self.mecid.encode_into(rest).map_err(input::short)?;
        match self.delegate {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        Ok(rest)
    }
}
