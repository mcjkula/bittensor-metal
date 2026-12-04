//! The call `System::kill_storage`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};

/// The index of the pallet `System` in the runtime.
pub const PALLET_INDEX: u8 = 0;

/// The index of the call `System::kill_storage` in its pallet.
pub const CALL_INDEX: u8 = 5;

/// The input of the arguments of the call `System::kill_storage`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `keys`, of type `Vec<Vec<u8>>`.
    pub keys: &'input dyn Items<&'input [u8]>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::prefix_len(self.keys.count())?)?;
        for index0 in 0..self.keys.count() {
            let item0 = self.keys.item(index0, lent)?;
            size = input::add(size, input::elements_len(item0.len(), 1)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.keys.count(), rest)?;
        for index0 in 0..self.keys.count() {
            let item0 = self.keys.item(index0, &mut Exclusive)?;
            rest = input::write_prefix(item0.len(), rest)?;
            rest = input::write_bytes(item0, rest)?;
        }
        Ok(rest)
    }
}
