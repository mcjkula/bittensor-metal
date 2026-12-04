//! The call `SubtensorModule::register_network_with_identity`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_subtensor::pallet::subnet_identity_v3::SubnetIdentityV3;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::register_network_with_identity` in its pallet.
pub const CALL_INDEX: u8 = 79;

/// The input of the arguments of the call `SubtensorModule::register_network_with_identity`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `identity`, of type `Option`.
    pub identity: Option<SubnetIdentityV3<'input>>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        match self.identity {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, value0.encoded_len(lent)?)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.hotkey.encode_into(rest).map_err(input::short)?;
        match self.identity {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.write(rest)?;
            }
        }
        Ok(rest)
    }
}
