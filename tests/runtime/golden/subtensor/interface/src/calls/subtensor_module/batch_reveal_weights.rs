//! The call `SubtensorModule::batch_reveal_weights`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::batch_reveal_weights` in its pallet.
pub const CALL_INDEX: u8 = 98;

/// The input of the arguments of the call `SubtensorModule::batch_reveal_weights`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `uids_list`, of type `Vec<Vec<u16>>`.
    pub uids_list: &'input dyn Items<&'input [u16]>,
    /// The field `values_list`, of type `Vec<Vec<u16>>`.
    pub values_list: &'input dyn Items<&'input [u16]>,
    /// The field `salts_list`, of type `Vec<Vec<u16>>`.
    pub salts_list: &'input dyn Items<&'input [u16]>,
    /// The field `version_keys`, of type `Vec<u64>`.
    pub version_keys: &'input [u64],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, input::prefix_len(self.uids_list.count())?)?;
        for index0 in 0..self.uids_list.count() {
            let item0 = self.uids_list.item(index0, lent)?;
            size = input::add(size, input::elements_len(item0.len(), 2)?)?;
        }
        size = input::add(size, input::prefix_len(self.values_list.count())?)?;
        for index0 in 0..self.values_list.count() {
            let item0 = self.values_list.item(index0, lent)?;
            size = input::add(size, input::elements_len(item0.len(), 2)?)?;
        }
        size = input::add(size, input::prefix_len(self.salts_list.count())?)?;
        for index0 in 0..self.salts_list.count() {
            let item0 = self.salts_list.item(index0, lent)?;
            size = input::add(size, input::elements_len(item0.len(), 2)?)?;
        }
        size = input::add(size, input::elements_len(self.version_keys.len(), 8)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.uids_list.count(), rest)?;
        for index0 in 0..self.uids_list.count() {
            let item0 = self.uids_list.item(index0, &mut Exclusive)?;
            rest = input::write_prefix(item0.len(), rest)?;
            for value1 in item0 {
                rest = input::write_scalar(*value1, rest)?;
            }
        }
        rest = input::write_prefix(self.values_list.count(), rest)?;
        for index0 in 0..self.values_list.count() {
            let item0 = self.values_list.item(index0, &mut Exclusive)?;
            rest = input::write_prefix(item0.len(), rest)?;
            for value1 in item0 {
                rest = input::write_scalar(*value1, rest)?;
            }
        }
        rest = input::write_prefix(self.salts_list.count(), rest)?;
        for index0 in 0..self.salts_list.count() {
            let item0 = self.salts_list.item(index0, &mut Exclusive)?;
            rest = input::write_prefix(item0.len(), rest)?;
            for value1 in item0 {
                rest = input::write_scalar(*value1, rest)?;
            }
        }
        rest = input::write_prefix(self.version_keys.len(), rest)?;
        for value0 in self.version_keys {
            rest = input::write_scalar(*value0, rest)?;
        }
        Ok(rest)
    }
}
