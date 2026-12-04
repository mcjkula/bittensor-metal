//! The call `SubtensorModule::set_children`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::set_children` in its pallet.
pub const CALL_INDEX: u8 = 67;

/// The input of `SubtensorModule.set_children.children`.
#[derive(Debug, Clone, Copy)]
pub struct ChildrenInputItem {
    /// The field `field_0`, of type `u64`.
    pub field_0: u64,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    pub field_1: AccountId32,
}

impl Encode for ChildrenInputItem {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, 8)?;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_scalar(self.field_0, rest)?;
        rest = self.field_1.encode_into(rest).map_err(input::short)?;
        Ok(rest)
    }
}

/// The input of the arguments of the call `SubtensorModule::set_children`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `children`, of type `Vec<(u64, sp_core::crypto::AccountId32)>`.
    pub children: &'input dyn Items<ChildrenInputItem>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, input::prefix_len(self.children.count())?)?;
        for index0 in 0..self.children.count() {
            let item0 = self.children.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.hotkey.encode_into(rest).map_err(input::short)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.children.count(), rest)?;
        for index0 in 0..self.children.count() {
            let item0 = self.children.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        Ok(rest)
    }
}
