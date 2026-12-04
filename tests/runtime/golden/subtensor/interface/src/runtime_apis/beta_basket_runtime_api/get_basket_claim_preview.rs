//! The runtime API method `BetaBasketRuntimeApi::get_basket_claim_preview`.

use scale::output::EncodeError;

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::rpc_info::basket_info::basket_claim_preview::{
    self, BasketClaimPreview,
};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of the inputs of `BetaBasketRuntimeApi::get_basket_claim_preview`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `coldkey`, of type `sp_core::crypto::AccountId32`.
    pub coldkey: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 64,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetBasketClaimPreviewInput` is 64 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetBasketClaimPreviewInput` is aligned to 1"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 64;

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
        rest = self.coldkey.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `BetaBasketRuntimeApi::get_basket_claim_preview`.
pub fn decode(input: &[u8]) -> Result<Option<BasketClaimPreview>, DecodeError> {
    basket_claim_preview::decode_optional(input)
}
