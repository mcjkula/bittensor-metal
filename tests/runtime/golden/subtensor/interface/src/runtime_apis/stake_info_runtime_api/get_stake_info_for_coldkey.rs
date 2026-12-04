//! The runtime API method `StakeInfoRuntimeApi::get_stake_info_for_coldkey`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The layout of the inputs of `StakeInfoRuntimeApi::get_stake_info_for_coldkey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `coldkey_account`, of type `sp_core::crypto::AccountId32`.
    pub coldkey_account: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 32,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeInfoForColdkeyInput` is 32 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeInfoForColdkeyInput` is aligned to 1"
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
        rest = self.coldkey_account.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the complete result of `StakeInfoRuntimeApi::get_stake_info_for_coldkey`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(815), None)
}
