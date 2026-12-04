//! The runtime API method `SwapRuntimeApi::sim_swap_tao_for_alpha`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor_swap_runtime_api::sim_swap_result::SimSwapResult;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `SwapRuntimeApi::sim_swap_tao_for_alpha`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub tao: TaoBalance,
}

const _: () = assert!(
    size_of::<Input>() == 16,
    "`BittensorMetalNodeSubtensorSwapRuntimeApiSimSwapTaoForAlphaInput` is 16 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorSwapRuntimeApiSimSwapTaoForAlphaInput` is aligned to 8"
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
        rest = self.tao.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SwapRuntimeApi::sim_swap_tao_for_alpha`.
pub fn decode(input: &[u8]) -> Result<SimSwapResult, DecodeError> {
    fixed::complete(input, SimSwapResult::decode)
}
