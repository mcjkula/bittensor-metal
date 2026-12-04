//! The type `pallet_subtensor::rpc_info::basket_info::BasketClaimPreview`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_subtensor::rpc_info::basket_info::BasketClaimPreview`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BasketClaimPreview {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `owed_shares`, of type `u64`.
    pub owed_shares: u64,
    /// The field `accrued_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub accrued_tao: TaoBalance,
    /// The field `redeemable_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub redeemable_tao: TaoBalance,
    /// The field `forfeited_tao_est`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub forfeited_tao_est: TaoBalance,
    /// The field `rows`, of type `u32`.
    pub rows: u32,
    /// The field `rows_to_sell`, of type `u32`.
    pub rows_to_sell: u32,
    /// The field `dust_rows`, of type `u32`.
    pub dust_rows: u32,
    /// The field `swept`, of type `u32`.
    pub swept: u32,
    /// The field `flushed_credits`, of type `u32`.
    pub flushed_credits: u32,
}

const _: () = assert!(
    size_of::<BasketClaimPreview>() == 88,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketClaimPreview` is 88 bytes"
);
const _: () = assert!(
    align_of::<BasketClaimPreview>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketClaimPreview` is aligned to 8"
);

impl BasketClaimPreview {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 84;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (owed_shares, rest) = fixed::scalar::<u64>(rest)?;
        let (accrued_tao, rest) = TaoBalance::decode(rest)?;
        let (redeemable_tao, rest) = TaoBalance::decode(rest)?;
        let (forfeited_tao_est, rest) = TaoBalance::decode(rest)?;
        let (rows, rest) = fixed::scalar::<u32>(rest)?;
        let (rows_to_sell, rest) = fixed::scalar::<u32>(rest)?;
        let (dust_rows, rest) = fixed::scalar::<u32>(rest)?;
        let (swept, rest) = fixed::scalar::<u32>(rest)?;
        let (flushed_credits, rest) = fixed::scalar::<u32>(rest)?;
        Ok((
            Self {
                hotkey,
                owed_shares,
                accrued_tao,
                redeemable_tao,
                forfeited_tao_est,
                rows,
                rows_to_sell,
                dust_rows,
                swept,
                flushed_credits,
            },
            rest,
        ))
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<BasketClaimPreview>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = BasketClaimPreview::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}
