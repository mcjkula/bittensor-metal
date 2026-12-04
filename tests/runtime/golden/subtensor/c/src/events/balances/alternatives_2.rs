//! The C alternatives of `Event`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C fields of the `Thawed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Thawed {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Thawed>() == 80 && align_of::<Thawed>() == 8, "the initialized payload");

/// The fixed C fields of the `TotalIssuanceForced` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TotalIssuanceForced {
    /// The `old` field of this event.
    pub old: TaoBalance,
    /// The `new` field of this event.
    pub new: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 64],
}

const _: () = assert!(
    size_of::<TotalIssuanceForced>() == 80 && align_of::<TotalIssuanceForced>() == 8,
    "the initialized payload"
);
