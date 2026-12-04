//! The call `SubtensorModule::swap_basket_many`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::swap_basket_many` in its pallet.
pub const CALL_INDEX: u8 = 151;

/// The input of `SubtensorModule.swap_basket_many.legs`.
#[derive(Debug, Clone, Copy)]
pub struct LegsInputItemsItem {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `subtensor_runtime_common::NetUid`.
    pub field_1: NetUid,
    /// The field `field_2`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub field_2: AlphaBalance,
    /// The field `field_3`, of type `u64`.
    pub field_3: u64,
}

impl Encode for LegsInputItemsItem {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, AlphaBalance::ENCODED_BYTES)?;
        size = input::add(size, 8)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.field_0.encode_into(rest).map_err(input::short)?;
        rest = self.field_1.encode_into(rest).map_err(input::short)?;
        rest = self.field_2.encode_into(rest).map_err(input::short)?;
        rest = input::write_scalar(self.field_3, rest)?;
        Ok(rest)
    }
}

/// The input of the arguments of the call `SubtensorModule::swap_basket_many`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `legs`, of type `bounded_collections::bounded_vec::BoundedVec`.
    pub legs: &'input dyn Items<LegsInputItemsItem>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, input::prefix_len(self.legs.count())?)?;
        for index0 in 0..self.legs.count() {
            let item0 = self.legs.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.hotkey.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.legs.count(), rest)?;
        for index0 in 0..self.legs.count() {
            let item0 = self.legs.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        Ok(rest)
    }
}
