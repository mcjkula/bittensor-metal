//! The runtime API method `AccountNonceApi::account_nonce`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of the inputs of `AccountNonceApi::account_nonce`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `account`, of type `sp_core::crypto::AccountId32`.
    pub account: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 32,
    "`BittensorMetalNodeSubtensorAccountNonceApiAccountNonceInput` is 32 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorAccountNonceApiAccountNonceInput` is aligned to 1"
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
        rest = self.account.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `AccountNonceApi::account_nonce`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
