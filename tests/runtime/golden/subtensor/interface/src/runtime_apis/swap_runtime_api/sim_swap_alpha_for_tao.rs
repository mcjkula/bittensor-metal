//! The runtime API method `SwapRuntimeApi::sim_swap_alpha_for_tao`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor_swap_runtime_api::sim_swap_result::SimSwapResult;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `SwapRuntimeApi::sim_swap_alpha_for_tao`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `alpha`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub alpha: AlphaBalance,
}

const _: () = assert!(
    size_of::<Input>() == 16,
    "`BittensorMetalNodeSubtensorSwapRuntimeApiSimSwapAlphaForTaoInput` is 16 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorSwapRuntimeApiSimSwapAlphaForTaoInput` is aligned to 8"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 10;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.netuid.encode_into(rest)?;
        rest = self.alpha.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SwapRuntimeApi::sim_swap_alpha_for_tao`.
pub fn decode(input: &[u8]) -> Result<SimSwapResult, DecodeError> {
    fixed::complete(input, SimSwapResult::decode)
}
