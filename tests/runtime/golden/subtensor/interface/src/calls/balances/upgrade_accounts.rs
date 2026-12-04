//! The call `Balances::upgrade_accounts`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The index of the pallet `Balances` in the runtime.
pub const PALLET_INDEX: u8 = 5;

/// The index of the call `Balances::upgrade_accounts` in its pallet.
pub const CALL_INDEX: u8 = 6;

/// The input of the arguments of the call `Balances::upgrade_accounts`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `who`, of type `Vec<sp_core::crypto::AccountId32>`.
    pub who: &'input [AccountId32],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.who.len(), AccountId32::ENCODED_BYTES)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.who.len(), rest)?;
        for value0 in self.who {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        Ok(rest)
    }
}
