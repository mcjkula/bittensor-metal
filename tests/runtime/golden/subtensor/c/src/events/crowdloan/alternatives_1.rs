//! The C alternatives of `Event`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::OptionalTaoBalance;

/// The fixed C fields of the `MaxContributionUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxContributionUpdated {
    /// The `crowdloan_id` field of this event.
    pub crowdloan_id: u32,
    /// The initialized bytes before `new_max_contribution`.
    pub padding_new_max_contribution: [u8; 4],
    /// The `new_max_contribution` field of this event.
    pub new_max_contribution: OptionalTaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () = assert!(
    size_of::<MaxContributionUpdated>() == 48 && align_of::<MaxContributionUpdated>() == 8,
    "the initialized payload"
);
