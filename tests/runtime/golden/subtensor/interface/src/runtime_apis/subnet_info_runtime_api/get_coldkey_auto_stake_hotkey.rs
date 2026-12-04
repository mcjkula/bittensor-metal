//! The runtime API method `SubnetInfoRuntimeApi::get_coldkey_auto_stake_hotkey`.

use scale::output::EncodeError;

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `SubnetInfoRuntimeApi::get_coldkey_auto_stake_hotkey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `coldkey`, of type `sp_core::crypto::AccountId32`.
    pub coldkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
}

const _: () = assert!(
    size_of::<Input>() == 34,
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetColdkeyAutoStakeHotkeyInput` is 34 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetColdkeyAutoStakeHotkeyInput` is aligned to 2"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 34;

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
        rest = self.coldkey.encode_into(rest)?;
        rest = self.netuid.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SubnetInfoRuntimeApi::get_coldkey_auto_stake_hotkey`.
pub fn decode(input: &[u8]) -> Result<Option<AccountId32>, DecodeError> {
    account_id32::decode_optional(input)
}
