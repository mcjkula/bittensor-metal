//! The C alternatives of `Event`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C fields of the `Created` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Created {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The `creator` field of this event.
    pub creator: AccountId32,
    /// The `end` field of this event.
    pub end: u32,
    /// The `cap` field of this event.
    pub cap: TaoBalance,
}

const _: () =
    assert!(size_of::<Created>() == 48 && align_of::<Created>() == 8, "the initialized payload");

/// The fixed C fields of the `Contributed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Contributed {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The `contributor` field of this event.
    pub contributor: AccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 4],
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}

const _: () = assert!(
    size_of::<Contributed>() == 48 && align_of::<Contributed>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `Withdrew` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Withdrew {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The `contributor` field of this event.
    pub contributor: AccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 4],
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}

const _: () =
    assert!(size_of::<Withdrew>() == 48 && align_of::<Withdrew>() == 8, "the initialized payload");

/// The fixed C fields of the `PartiallyRefunded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct PartiallyRefunded {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 44],
}

const _: () = assert!(
    size_of::<PartiallyRefunded>() == 48 && align_of::<PartiallyRefunded>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `AllRefunded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AllRefunded {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 44],
}

const _: () = assert!(
    size_of::<AllRefunded>() == 48 && align_of::<AllRefunded>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `Finalized` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Finalized {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 44],
}

const _: () = assert!(
    size_of::<Finalized>() == 48 && align_of::<Finalized>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `Dissolved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Dissolved {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 44],
}

const _: () = assert!(
    size_of::<Dissolved>() == 48 && align_of::<Dissolved>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `MinContributionUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinContributionUpdated {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The initialized bytes before `new_min_contribution`.
    pub padding_new_min_contribution: [u8; 4],
    /// The `new_min_contribution` field of this event.
    pub new_min_contribution: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<MinContributionUpdated>() == 48 && align_of::<MinContributionUpdated>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `EndUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct EndUpdated {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The `new_end` field of this event.
    pub new_end: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<EndUpdated>() == 48 && align_of::<EndUpdated>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `CapUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CapUpdated {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The initialized bytes before `new_cap`.
    pub padding_new_cap: [u8; 4],
    /// The `new_cap` field of this event.
    pub new_cap: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<CapUpdated>() == 48 && align_of::<CapUpdated>() == 8,
    "the initialized payload"
);
