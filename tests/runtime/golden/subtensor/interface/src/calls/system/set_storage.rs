//! The call `System::set_storage`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};

/// The index of the pallet `System` in the runtime.
pub const PALLET_INDEX: u8 = 0;

/// The index of the call `System::set_storage` in its pallet.
pub const CALL_INDEX: u8 = 4;

/// The input of `System.set_storage.items`.
#[derive(Debug, Clone, Copy)]
pub struct ItemsInputItem<'input> {
    /// The field `field_0`, of type `Vec<u8>`.
    pub field_0: &'input [u8],
    /// The field `field_1`, of type `Vec<u8>`.
    pub field_1: &'input [u8],
}

impl Encode for ItemsInputItem<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::elements_len(self.field_0.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.field_1.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.field_0.len(), rest)?;
        rest = input::write_bytes(self.field_0, rest)?;
        rest = input::write_prefix(self.field_1.len(), rest)?;
        rest = input::write_bytes(self.field_1, rest)?;
        Ok(rest)
    }
}

/// The input of the arguments of the call `System::set_storage`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `items`, of type `Vec<(Vec<u8>, Vec<u8>)>`.
    pub items: &'input dyn Items<ItemsInputItem<'input>>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::prefix_len(self.items.count())?)?;
        for index0 in 0..self.items.count() {
            let item0 = self.items.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.items.count(), rest)?;
        for index0 in 0..self.items.count() {
            let item0 = self.items.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        Ok(rest)
    }
}
