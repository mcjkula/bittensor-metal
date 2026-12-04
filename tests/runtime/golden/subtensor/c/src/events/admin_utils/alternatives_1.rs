//! The C alternatives of `Event`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;

/// The fixed C fields of the `BasketTradingFrozenSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketTradingFrozenSet {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `frozen` field of this event.
    pub frozen: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<BasketTradingFrozenSet>() == 40 && align_of::<BasketTradingFrozenSet>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `BasketDailyTurnoverCapSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketDailyTurnoverCapSet {
    /// The `cap` field of this event.
    pub cap: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 38],
}

const _: () = assert!(
    size_of::<BasketDailyTurnoverCapSet>() == 40 && align_of::<BasketDailyTurnoverCapSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BasketLiquidityCapSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketLiquidityCapSet {
    /// The `cap` field of this event.
    pub cap: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 38],
}

const _: () = assert!(
    size_of::<BasketLiquidityCapSet>() == 40 && align_of::<BasketLiquidityCapSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BasketClaimDustSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketClaimDustSet {
    /// The `row_cap_rao` field of this event.
    pub row_cap_rao: u64,
    /// The `row_bps` field of this event.
    pub row_bps: u16,
    /// The initialized bytes before `slice_rao`.
    pub padding_slice_rao: [u8; 6],
    /// The `slice_rao` field of this event.
    pub slice_rao: u64,
    /// The `forfeit_cap_rao` field of this event.
    pub forfeit_cap_rao: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () = assert!(
    size_of::<BasketClaimDustSet>() == 40 && align_of::<BasketClaimDustSet>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `BasketMinTradeTaoSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketMinTradeTaoSet {
    /// The `min_trade_rao` field of this event.
    pub min_trade_rao: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<BasketMinTradeTaoSet>() == 40 && align_of::<BasketMinTradeTaoSet>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `HashedAccountsToggled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct HashedAccountsToggled {
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 39],
}

const _: () = assert!(
    size_of::<HashedAccountsToggled>() == 40 && align_of::<HashedAccountsToggled>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `TaoUsdPriceOracleSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TaoUsdPriceOracleSet {
    /// The `oracle` field of this event.
    pub oracle: OptionalAccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<TaoUsdPriceOracleSet>() == 40 && align_of::<TaoUsdPriceOracleSet>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `SubnetGammaEnabledSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetGammaEnabledSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 37],
}

const _: () = assert!(
    size_of::<SubnetGammaEnabledSet>() == 40 && align_of::<SubnetGammaEnabledSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `GammaEnabledSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaEnabledSet {
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 39],
}

const _: () = assert!(
    size_of::<GammaEnabledSet>() == 40 && align_of::<GammaEnabledSet>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `HashedAccountRegistrationDepositSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct HashedAccountRegistrationDepositSet {
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<HashedAccountRegistrationDepositSet>() == 40
        && align_of::<HashedAccountRegistrationDepositSet>() == 8,
    "the initialized payload"
);
