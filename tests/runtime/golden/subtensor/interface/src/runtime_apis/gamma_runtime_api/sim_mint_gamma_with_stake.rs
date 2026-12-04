//! The runtime API method `GammaRuntimeApi::sim_mint_gamma_with_stake`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::gamma_runtime_api_sim_mint_gamma::{self, ResultKind};

/// Decodes the complete SCALE result of `GammaRuntimeApi::sim_mint_gamma_with_stake`.
pub fn decode(input: &[u8]) -> Result<ResultKind, DecodeError> {
    fixed::complete(input, gamma_runtime_api_sim_mint_gamma::read)
}
/// The layout of the inputs of `GammaRuntimeApi::sim_mint_gamma_with_stake`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `alpha_amount`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub alpha_amount: AlphaBalance,
}

const _: () = assert!(
    size_of::<Input>() == 16,
    "`BittensorMetalNodeSubtensorGammaRuntimeApiSimMintGammaWithStakeInput` is 16 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorGammaRuntimeApiSimMintGammaWithStakeInput` is aligned to 8"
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
        rest = self.alpha_amount.encode_into(rest)?;
        Ok(rest)
    }
}
