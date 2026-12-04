//! The C alternatives of `Event`.

use runtime_interface::registry::frame_support::tokens::balance_status::BalanceStatus;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C fields of the `Endowed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Endowed {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The `free_balance` field of this event.
    pub free_balance: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Endowed>() == 80 && align_of::<Endowed>() == 8, "the initialized payload");

/// The fixed C fields of the `DustLost` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct DustLost {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<DustLost>() == 80 && align_of::<DustLost>() == 8, "the initialized payload");

/// The fixed C fields of the `Transfer` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Transfer {
    /// The `from` field of this event.
    pub from: AccountId32,
    /// The `to` field of this event.
    pub to: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () =
    assert!(size_of::<Transfer>() == 80 && align_of::<Transfer>() == 8, "the initialized payload");

/// The fixed C fields of the `BalanceSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BalanceSet {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `free` field of this event.
    pub free: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<BalanceSet>() == 80 && align_of::<BalanceSet>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `Reserved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Reserved {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Reserved>() == 80 && align_of::<Reserved>() == 8, "the initialized payload");

/// The fixed C fields of the `Unreserved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Unreserved {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<Unreserved>() == 80 && align_of::<Unreserved>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `ReserveRepatriated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ReserveRepatriated {
    /// The `from` field of this event.
    pub from: AccountId32,
    /// The `to` field of this event.
    pub to: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The `destination_status` field of this event.
    pub destination_status: BalanceStatus,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<ReserveRepatriated>() == 80 && align_of::<ReserveRepatriated>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `Deposit` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Deposit {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Deposit>() == 80 && align_of::<Deposit>() == 8, "the initialized payload");

/// The fixed C fields of the `Withdraw` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Withdraw {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Withdraw>() == 80 && align_of::<Withdraw>() == 8, "the initialized payload");

/// The fixed C fields of the `Slashed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Slashed {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Slashed>() == 80 && align_of::<Slashed>() == 8, "the initialized payload");
