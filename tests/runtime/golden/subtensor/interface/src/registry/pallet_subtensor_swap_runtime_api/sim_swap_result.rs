//! The type `pallet_subtensor_swap_runtime_api::SimSwapResult`.

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_subtensor_swap_runtime_api::SimSwapResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SimSwapResult {
    /// The field `tao_amount`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub tao_amount: TaoBalance,
    /// The field `alpha_amount`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub alpha_amount: AlphaBalance,
    /// The field `tao_fee`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub tao_fee: TaoBalance,
    /// The field `alpha_fee`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub alpha_fee: AlphaBalance,
    /// The field `tao_slippage`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub tao_slippage: TaoBalance,
    /// The field `alpha_slippage`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub alpha_slippage: AlphaBalance,
}

const _: () = assert!(
    size_of::<SimSwapResult>() == 48,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapRuntimeApiSimSwapResult` is 48 bytes"
);
const _: () = assert!(
    align_of::<SimSwapResult>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapRuntimeApiSimSwapResult` is aligned to 8"
);

impl SimSwapResult {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 48;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (tao_amount, rest) = TaoBalance::decode(rest)?;
        let (alpha_amount, rest) = AlphaBalance::decode(rest)?;
        let (tao_fee, rest) = TaoBalance::decode(rest)?;
        let (alpha_fee, rest) = AlphaBalance::decode(rest)?;
        let (tao_slippage, rest) = TaoBalance::decode(rest)?;
        let (alpha_slippage, rest) = AlphaBalance::decode(rest)?;
        Ok((
            Self { tao_amount, alpha_amount, tao_fee, alpha_fee, tao_slippage, alpha_slippage },
            rest,
        ))
    }
}
