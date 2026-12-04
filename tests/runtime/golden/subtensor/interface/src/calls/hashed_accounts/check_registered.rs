//! The call `HashedAccounts::check_registered`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_hashed::registration_descriptor::RegistrationDescriptor;

/// The index of the pallet `HashedAccounts` in the runtime.
pub const PALLET_INDEX: u8 = 33;

/// The index of the call `HashedAccounts::check_registered` in its pallet.
pub const CALL_INDEX: u8 = 1;

/// The input of the arguments of the call `HashedAccounts::check_registered`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `descriptor`, of type `subtensor_hashed::RegistrationDescriptor`.
    pub descriptor: RegistrationDescriptor,
}

impl Encode for Arguments {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.descriptor.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.descriptor.write(rest)?;
        Ok(rest)
    }
}
