//! The call `AdminUtils::sudo_set_subnet_emission_weights_v2`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::pallet_subtensor::subnets::emission_weights::emission_slot::EmissionSlot;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_subnet_emission_weights_v2` in its pallet.
pub const CALL_INDEX: u8 = 120;

/// The input of `AdminUtils.sudo_set_subnet_emission_weights_v2.split`.
#[derive(Debug, Clone, Copy)]
pub struct SplitInputItemsItem {
    /// The field `field_0`, of type
    /// `pallet_subtensor::subnets::emission_weights::EmissionSlot`.
    pub field_0: EmissionSlot,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

impl Encode for SplitInputItemsItem {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.field_0.encoded_len(lent)?)?;
        size = input::add(size, 8)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.field_0.write(rest)?;
        rest = input::write_scalar(self.field_1, rest)?;
        Ok(rest)
    }
}

/// The input of the arguments of the call `AdminUtils::sudo_set_subnet_emission_weights_v2`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `split`, of type `bounded_collections::bounded_vec::BoundedVec`.
    pub split: &'input dyn Items<SplitInputItemsItem>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, input::prefix_len(self.split.count())?)?;
        for index0 in 0..self.split.count() {
            let item0 = self.split.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.split.count(), rest)?;
        for index0 in 0..self.split.count() {
            let item0 = self.split.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        Ok(rest)
    }
}
