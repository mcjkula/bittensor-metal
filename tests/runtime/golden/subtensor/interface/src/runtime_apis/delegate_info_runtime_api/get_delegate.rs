//! The runtime API method `DelegateInfoRuntimeApi::get_delegate`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::variants::delegate_info_runtime_api_get_delegate::{self, OptionKind};

/// Decodes the complete SCALE result of `DelegateInfoRuntimeApi::get_delegate`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, delegate_info_runtime_api_get_delegate::read)
}
/// The layout of the inputs of `DelegateInfoRuntimeApi::get_delegate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `delegate_account`, of type `sp_core::crypto::AccountId32`.
    pub delegate_account: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 32,
    "`BittensorMetalNodeSubtensorDelegateInfoRuntimeApiGetDelegateInput` is 32 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorDelegateInfoRuntimeApiGetDelegateInput` is aligned to 1"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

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
        rest = self.delegate_account.encode_into(rest)?;
        Ok(rest)
    }
}
