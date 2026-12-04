//! The runtime API method `StakeInfoRuntimeApi::get_stake_info_for_hotkey_coldkey_netuid`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::rpc_info::stake_info::stake::Stake;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `StakeInfoRuntimeApi::get_stake_info_for_hotkey_coldkey_netuid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `hotkey_account`, of type `sp_core::crypto::AccountId32`.
    pub hotkey_account: AccountId32,
    /// The field `coldkey_account`, of type `sp_core::crypto::AccountId32`.
    pub coldkey_account: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
}

const _: () = assert!(
    size_of::<Input>() == 66,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeInfoForHotkeyColdkeyNetuidInput` is 66 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeInfoForHotkeyColdkeyNetuidInput` is aligned to 2"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 66;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.hotkey_account.encode_into(rest)?;
        rest = self.coldkey_account.encode_into(rest)?;
        rest = self.netuid.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes all of the SCALE result of
/// `StakeInfoRuntimeApi::get_stake_info_for_hotkey_coldkey_netuid`.
pub fn decode(input: &[u8]) -> Result<Option<Stake>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = Stake::read(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}
