//! The C alternatives of `Event`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C fields of the `Minted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Minted {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Minted>() == 80 && align_of::<Minted>() == 8, "the initialized payload");

/// The fixed C fields of the `Burned` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Burned {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Burned>() == 80 && align_of::<Burned>() == 8, "the initialized payload");

/// The fixed C fields of the `Suspended` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Suspended {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<Suspended>() == 80 && align_of::<Suspended>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `Restored` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Restored {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Restored>() == 80 && align_of::<Restored>() == 8, "the initialized payload");

/// The fixed C fields of the `Upgraded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Upgraded {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 48],
}

const _: () =
    assert!(size_of::<Upgraded>() == 80 && align_of::<Upgraded>() == 1, "the initialized payload");

/// The fixed C fields of the `Issued` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Issued {
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 72],
}

const _: () =
    assert!(size_of::<Issued>() == 80 && align_of::<Issued>() == 8, "the initialized payload");

/// The fixed C fields of the `Rescinded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Rescinded {
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 72],
}

const _: () = assert!(
    size_of::<Rescinded>() == 80 && align_of::<Rescinded>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `Locked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Locked {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Locked>() == 80 && align_of::<Locked>() == 8, "the initialized payload");

/// The fixed C fields of the `Unlocked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Unlocked {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Unlocked>() == 80 && align_of::<Unlocked>() == 8, "the initialized payload");

/// The fixed C fields of the `Frozen` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Frozen {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () =
    assert!(size_of::<Frozen>() == 80 && align_of::<Frozen>() == 8, "the initialized payload");
