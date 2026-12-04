//! The call `SubtensorModule::commit_timelocked_mechanism_weights_for`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::commit_timelocked_mechanism_weights_for` in its
/// pallet.
pub const CALL_INDEX: u8 = 174;

/// The input of the arguments of the call
/// `SubtensorModule::commit_timelocked_mechanism_weights_for`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `commit`, of type `bounded_collections::bounded_vec::BoundedVec`.
    pub commit: &'input [u8],
    /// The field `reveal_round`, of type `u64`.
    pub reveal_round: u64,
    /// The field `commit_reveal_version`, of type `u16`.
    pub commit_reveal_version: u16,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, MechId::ENCODED_BYTES)?;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, input::elements_len(self.commit.len(), 1)?)?;
        size = input::add(size, 8)?;
        size = input::add(size, 2)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = self.mecid.encode_into(rest).map_err(input::short)?;
        rest = self.hotkey.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.commit.len(), rest)?;
        rest = input::write_bytes(self.commit, rest)?;
        rest = input::write_scalar(self.reveal_round, rest)?;
        rest = input::write_scalar(self.commit_reveal_version, rest)?;
        Ok(rest)
    }
}
