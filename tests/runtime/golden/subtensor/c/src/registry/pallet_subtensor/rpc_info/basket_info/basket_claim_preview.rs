//! The type `pallet_subtensor::rpc_info::basket_info::BasketClaimPreview`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::basket_claim_preview::BasketClaimPreview;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C representation of `pallet_subtensor::rpc_info::basket_info::BasketClaimPreview`
/// with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BasketClaimPreviewRecord {
    /// The C field `hotkey` of this record.
    pub hotkey: AccountId32,
    /// The C field `owed_shares` of this record.
    pub owed_shares: u64,
    /// The C field `accrued_tao` of this record.
    pub accrued_tao: TaoBalance,
    /// The C field `redeemable_tao` of this record.
    pub redeemable_tao: TaoBalance,
    /// The C field `forfeited_tao_est` of this record.
    pub forfeited_tao_est: TaoBalance,
    /// The C field `rows` of this record.
    pub rows: u32,
    /// The C field `rows_to_sell` of this record.
    pub rows_to_sell: u32,
    /// The C field `dust_rows` of this record.
    pub dust_rows: u32,
    /// The C field `swept` of this record.
    pub swept: u32,
    /// The C field `flushed_credits` of this record.
    pub flushed_credits: u32,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 4],
}

const _: () = assert!(
    size_of::<BasketClaimPreviewRecord>() == 88 && align_of::<BasketClaimPreviewRecord>() == 8,
    "every output byte is initialized"
);

impl From<BasketClaimPreview> for BasketClaimPreviewRecord {
    fn from(value: BasketClaimPreview) -> Self {
        Self {
            hotkey: value.hotkey,
            owed_shares: value.owed_shares,
            accrued_tao: value.accrued_tao,
            redeemable_tao: value.redeemable_tao,
            forfeited_tao_est: value.forfeited_tao_est,
            rows: value.rows,
            rows_to_sell: value.rows_to_sell,
            dust_rows: value.dust_rows,
            swept: value.swept,
            flushed_credits: value.flushed_credits,
            tail_padding: [0; 4],
        }
    }
}

/// The C representation of an optional
/// `pallet_subtensor::rpc_info::basket_info::BasketClaimPreview`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalBasketClaimPreview {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: BasketClaimPreviewRecord,
}

const _: () = assert!(
    size_of::<OptionalBasketClaimPreview>() == 96 && align_of::<OptionalBasketClaimPreview>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<BasketClaimPreview>> for OptionalBasketClaimPreview {
    fn from(value: Option<BasketClaimPreview>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                BasketClaimPreview {
                    hotkey: AccountId32 { value: [0; 32] },
                    owed_shares: 0,
                    accrued_tao: TaoBalance { value: 0 },
                    redeemable_tao: TaoBalance { value: 0 },
                    forfeited_tao_est: TaoBalance { value: 0 },
                    rows: 0,
                    rows_to_sell: 0,
                    dust_rows: 0,
                    swept: 0,
                    flushed_credits: 0,
                },
            ),
        };
        Self { kind, padding: [0; 7], value: BasketClaimPreviewRecord::from(value) }
    }
}
