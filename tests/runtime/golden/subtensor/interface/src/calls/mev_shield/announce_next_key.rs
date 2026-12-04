//! The call `MevShield::announce_next_key`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The index of the pallet `MevShield` in the runtime.
pub const PALLET_INDEX: u8 = 30;

/// The index of the call `MevShield::announce_next_key` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The input of the arguments of the call `MevShield::announce_next_key`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `enc_key`, of type `Option`.
    pub enc_key: Option<&'input [u8]>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        match self.enc_key {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, input::elements_len(value0.len(), 1)?)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        match self.enc_key {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_prefix(value0.len(), rest)?;
                rest = input::write_bytes(value0, rest)?;
            }
        }
        Ok(rest)
    }
}
