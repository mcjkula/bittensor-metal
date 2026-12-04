//! The runtime API method `GammaRuntimeApi::get_gamma_deposit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::gamma_runtime_api_get_gamma_deposit::{self, OptionKind};

/// Decodes the complete SCALE result of `GammaRuntimeApi::get_gamma_deposit`.
pub fn decode(input: &[u8]) -> Result<OptionKind, DecodeError> {
    fixed::complete(input, gamma_runtime_api_get_gamma_deposit::read)
}
/// The layout of the inputs of `GammaRuntimeApi::get_gamma_deposit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 34,
    "`BittensorMetalNodeSubtensorGammaRuntimeApiGetGammaDepositInput` is 34 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorGammaRuntimeApiGetGammaDepositInput` is aligned to 2"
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
        rest = self.netuid.encode_into(rest)?;
        rest = self.hotkey.encode_into(rest)?;
        Ok(rest)
    }
}
