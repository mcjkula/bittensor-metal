//! The runtime API method `BetaBasketRuntimeApi::get_validator_basket_summary`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::rpc_info::basket_info::basket_summary::BasketSummary;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// Decodes the complete SCALE result of `BetaBasketRuntimeApi::get_validator_basket_summary`.
pub fn decode(input: &[u8]) -> Result<BasketSummary<'_>, DecodeError> {
    fixed::complete(input, BasketSummary::read)
}
/// The layout of the inputs of `BetaBasketRuntimeApi::get_validator_basket_summary`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 32,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetValidatorBasketSummaryInput` is 32 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetValidatorBasketSummaryInput` is aligned to 1"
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
        rest = self.hotkey.encode_into(rest)?;
        Ok(rest)
    }
}
