//! The call `SubtensorModule::batch_set_weights`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::batch_set_weights` in its pallet.
pub const CALL_INDEX: u8 = 80;

/// The input of `SubtensorModule.batch_set_weights.weights`.
#[derive(Debug, Clone, Copy)]
pub struct WeightsInputItemItem {
    /// The field `field_0`, of type `Compact<u16>`.
    pub field_0: u16,
    /// The field `field_1`, of type `Compact<u16>`.
    pub field_1: u16,
}

impl Encode for WeightsInputItemItem {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::compact_len(u128::from(self.field_0)))?;
        size = input::add(size, input::compact_len(u128::from(self.field_1)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_compact(u128::from(self.field_0), rest)?;
        rest = input::write_compact(u128::from(self.field_1), rest)?;
        Ok(rest)
    }
}

/// The input of the arguments of the call `SubtensorModule::batch_set_weights`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuids`, of type `Vec<Compact<subtensor_runtime_common::NetUid>>`.
    pub netuids: &'input [NetUid],
    /// The field `weights`, of type `Vec<Vec<(Compact<u16>, Compact<u16>)>>`.
    pub weights: &'input dyn Items<&'input dyn Items<WeightsInputItemItem>>,
    /// The field `version_keys`, of type `Vec<Compact<u64>>`.
    pub version_keys: &'input [u64],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::prefix_len(self.netuids.len())?)?;
        for value0 in self.netuids {
            size = input::add(size, input::compact_len(u128::from(value0.value)))?;
        }
        size = input::add(size, input::prefix_len(self.weights.count())?)?;
        for index0 in 0..self.weights.count() {
            let item0 = self.weights.item(index0, lent)?;
            size = input::add(size, input::prefix_len(item0.count())?)?;
            for index1 in 0..item0.count() {
                let item1 = item0.item(index1, lent)?;
                size = input::add(size, item1.encoded_len(lent)?)?;
            }
        }
        size = input::add(size, input::prefix_len(self.version_keys.len())?)?;
        for value0 in self.version_keys {
            size = input::add(size, input::compact_len(u128::from(*value0)))?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.netuids.len(), rest)?;
        for value0 in self.netuids {
            rest = input::write_compact(u128::from(value0.value), rest)?;
        }
        rest = input::write_prefix(self.weights.count(), rest)?;
        for index0 in 0..self.weights.count() {
            let item0 = self.weights.item(index0, &mut Exclusive)?;
            rest = input::write_prefix(item0.count(), rest)?;
            for index1 in 0..item0.count() {
                let item1 = item0.item(index1, &mut Exclusive)?;
                rest = item1.write(rest)?;
            }
        }
        rest = input::write_prefix(self.version_keys.len(), rest)?;
        for value0 in self.version_keys {
            rest = input::write_compact(u128::from(*value0), rest)?;
        }
        Ok(rest)
    }
}
