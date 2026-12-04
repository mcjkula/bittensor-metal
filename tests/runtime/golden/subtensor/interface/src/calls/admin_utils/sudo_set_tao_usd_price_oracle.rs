//! The call `AdminUtils::sudo_set_tao_usd_price_oracle`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_tao_usd_price_oracle` in its pallet.
pub const CALL_INDEX: u8 = 116;

/// The input of the arguments of the call `AdminUtils::sudo_set_tao_usd_price_oracle`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `oracle`, of type `Option`.
    pub oracle: Option<AccountId32>,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        match self.oracle {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, AccountId32::ENCODED_BYTES)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        match self.oracle {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        Ok(rest)
    }
}
