//! The call `MevShield::store_encrypted`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The index of the pallet `MevShield` in the runtime.
pub const PALLET_INDEX: u8 = 30;

/// The index of the call `MevShield::store_encrypted` in its pallet.
pub const CALL_INDEX: u8 = 2;

/// The input of the arguments of the call `MevShield::store_encrypted`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `encrypted_call`, of type `bounded_collections::bounded_vec::BoundedVec`.
    pub encrypted_call: &'input [u8],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.encrypted_call.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.encrypted_call.len(), rest)?;
        rest = input::write_bytes(self.encrypted_call, rest)?;
        Ok(rest)
    }
}
