//! The runtime API method `StakeInfoRuntimeApi::get_stake_fee`.

use scale::output;

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The input of `StakeInfoRuntimeApi::get_stake_fee`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `origin`, of type `Option`.
    pub origin: Option<OriginInputFields>,
    /// The field `origin_coldkey_account`, of type `sp_core::crypto::AccountId32`.
    pub origin_coldkey_account: AccountId32,
    /// The field `destination`, of type `Option`.
    pub destination: Option<OriginInputFields>,
    /// The field `destination_coldkey_account`, of type `sp_core::crypto::AccountId32`.
    pub destination_coldkey_account: AccountId32,
    /// The field `amount`, of type `u64`.
    pub amount: u64,
}

impl Encode for Input {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, input::EncodeError> {
        let mut size: usize = 0;
        match self.origin {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, OriginInputFields::ENCODED_BYTES)?;
            }
        }
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        match self.destination {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, OriginInputFields::ENCODED_BYTES)?;
            }
        }
        size = input::add(size, AccountId32::ENCODED_BYTES)?;
        size = input::add(size, 8)?;
        Ok(size)
    }

    fn write<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], input::EncodeError> {
        let mut rest = output;
        match self.origin {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = self.origin_coldkey_account.encode_into(rest).map_err(input::short)?;
        match self.destination {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = self.destination_coldkey_account.encode_into(rest).map_err(input::short)?;
        rest = input::write_scalar(self.amount, rest)?;
        Ok(rest)
    }
}

/// The layout of the inline field of `StakeInfoRuntimeApi.get_stake_fee.origin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct OriginInputFields {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
    /// The field `field_1`, of type `subtensor_runtime_common::NetUid`.
    pub field_1: NetUid,
}

const _: () = assert!(
    size_of::<OriginInputFields>() == 34,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeFeeOriginInput.value.some.value` is 34 bytes"
);
const _: () = assert!(
    align_of::<OriginInputFields>() == 2,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeFeeOriginInput.value.some.value` is aligned to 2"
);

impl OriginInputFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 34;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], output::EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(output::EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.field_0.encode_into(rest)?;
        rest = self.field_1.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `StakeInfoRuntimeApi::get_stake_fee`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
