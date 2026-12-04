//! The runtime API method `BetaBasketRuntimeApi::get_root_basket_claim_previews`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The layout of the inputs of `BetaBasketRuntimeApi::get_root_basket_claim_previews`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `coldkey`, of type `sp_core::crypto::AccountId32`.
    pub coldkey: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 32,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetRootBasketClaimPreviewsInput` is 32 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetRootBasketClaimPreviewsInput` is aligned to 1"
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
        rest = self.coldkey.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the complete result of `BetaBasketRuntimeApi::get_root_basket_claim_previews`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(853), None)
}
