//! The runtime API method `StakeInfoRuntimeApi::get_hotkey_conviction`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `StakeInfoRuntimeApi::get_hotkey_conviction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
}

const _: () = assert!(
    size_of::<Input>() == 34,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetHotkeyConvictionInput` is 34 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetHotkeyConvictionInput` is aligned to 2"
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
        rest = self.hotkey.encode_into(rest)?;
        rest = self.netuid.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `StakeInfoRuntimeApi::get_hotkey_conviction`.
pub fn decode(input: &[u8]) -> Result<FixedU128, DecodeError> {
    fixed::complete(input, FixedU128::decode)
}
