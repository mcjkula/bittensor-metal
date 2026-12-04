//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_15, payloads_16};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `VotingPowerTrackingDisableScheduled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct VotingPowerTrackingDisableScheduled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `disable_at_block`.
    pub padding_disable_at_block: [u8; 6],
    /// The `disable_at_block` field of this event.
    pub disable_at_block: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<VotingPowerTrackingDisableScheduled>()
        == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<VotingPowerTrackingDisableScheduled>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `VotingPowerTrackingDisableScheduled` variant.
pub(crate) fn publish_121(fields: payloads_15::VotingPowerTrackingDisableScheduled) -> EventRecord {
    let payloads_15::VotingPowerTrackingDisableScheduled { netuid, disable_at_block } = fields;
    EventRecord {
        kind: 121,
        padding: [0; 7],
        value: Payload {
            voting_power_tracking_disable_scheduled: VotingPowerTrackingDisableScheduled {
                netuid,
                padding_disable_at_block: [0; 6],
                disable_at_block,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `VotingPowerTrackingDisabled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct VotingPowerTrackingDisabled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<VotingPowerTrackingDisabled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<VotingPowerTrackingDisabled>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `VotingPowerTrackingDisabled` variant.
pub(crate) fn publish_122(fields: payloads_15::VotingPowerTrackingDisabled) -> EventRecord {
    let payloads_15::VotingPowerTrackingDisabled { netuid } = fields;
    EventRecord {
        kind: 122,
        padding: [0; 7],
        value: Payload {
            voting_power_tracking_disabled: VotingPowerTrackingDisabled {
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `VotingPowerEmaAlphaSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct VotingPowerEmaAlphaSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `alpha`.
    pub padding_alpha: [u8; 6],
    /// The `alpha` field of this event.
    pub alpha: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<VotingPowerEmaAlphaSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<VotingPowerEmaAlphaSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `VotingPowerEmaAlphaSet` variant.
pub(crate) fn publish_123(fields: payloads_15::VotingPowerEmaAlphaSet) -> EventRecord {
    let payloads_15::VotingPowerEmaAlphaSet { netuid, alpha } = fields;
    EventRecord {
        kind: 123,
        padding: [0; 7],
        value: Payload {
            voting_power_ema_alpha_set: VotingPowerEmaAlphaSet {
                netuid,
                padding_alpha: [0; 6],
                alpha,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetLeaseDividendsDistributed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetLeaseDividendsDistributed {
    /// The `lease_id` field of this event.
    pub lease_id: u32,
    /// The `contributor` field of this event.
    pub contributor: AccountId32,
    /// The initialized bytes before `alpha`.
    pub padding_alpha: [u8; 4],
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<SubnetLeaseDividendsDistributed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetLeaseDividendsDistributed>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetLeaseDividendsDistributed` variant.
pub(crate) fn publish_124(fields: &payloads_15::SubnetLeaseDividendsDistributed) -> EventRecord {
    let payloads_15::SubnetLeaseDividendsDistributed { lease_id, contributor, alpha } = *fields;
    EventRecord {
        kind: 124,
        padding: [0; 7],
        value: Payload {
            subnet_lease_dividends_distributed: SubnetLeaseDividendsDistributed {
                lease_id,
                contributor,
                padding_alpha: [0; 4],
                alpha,
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `AddStakeBurn` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AddStakeBurn {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 208 } else { 376 }],
}

const _: () = assert!(
    size_of::<AddStakeBurn>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AddStakeBurn>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AddStakeBurn` variant.
pub(crate) fn publish_125(fields: &payloads_15::AddStakeBurn) -> EventRecord {
    let payloads_15::AddStakeBurn { netuid, hotkey, amount, alpha } = *fields;
    EventRecord {
        kind: 125,
        padding: [0; 7],
        value: Payload {
            add_stake_burn: AddStakeBurn {
                netuid,
                hotkey,
                padding_amount: [0; 6],
                amount,
                alpha,
                padding: [0; if size_of::<usize>() == 4 { 208 } else { 376 }],
            },
        },
    }
}

/// The fixed C fields of the `NetworkDissolveCleanupCompleted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkDissolveCleanupCompleted {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<NetworkDissolveCleanupCompleted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkDissolveCleanupCompleted>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkDissolveCleanupCompleted` variant.
pub(crate) fn publish_126(fields: payloads_15::NetworkDissolveCleanupCompleted) -> EventRecord {
    let payloads_15::NetworkDissolveCleanupCompleted { netuid } = fields;
    EventRecord {
        kind: 126,
        padding: [0; 7],
        value: Payload {
            network_dissolve_cleanup_completed: NetworkDissolveCleanupCompleted {
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `ColdkeySwapCleared` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ColdkeySwapCleared {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 232 } else { 400 }],
}

const _: () = assert!(
    size_of::<ColdkeySwapCleared>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ColdkeySwapCleared>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ColdkeySwapCleared` variant.
pub(crate) fn publish_127(fields: &payloads_15::ColdkeySwapCleared) -> EventRecord {
    let payloads_15::ColdkeySwapCleared { who } = *fields;
    EventRecord {
        kind: 127,
        padding: [0; 7],
        value: Payload {
            coldkey_swap_cleared: ColdkeySwapCleared {
                who,
                padding: [0; if size_of::<usize>() == 4 { 232 } else { 400 }],
            },
        },
    }
}

/// The fixed C fields of the `TransactionFeePaidWithAlpha` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TransactionFeePaidWithAlpha {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `alpha_fee`.
    pub padding_alpha_fee: [u8; 6],
    /// The `alpha_fee` field of this event.
    pub alpha_fee: AlphaBalance,
    /// The `tao_amount` field of this event.
    pub tao_amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 208 } else { 376 }],
}

const _: () = assert!(
    size_of::<TransactionFeePaidWithAlpha>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TransactionFeePaidWithAlpha>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TransactionFeePaidWithAlpha` variant.
pub(crate) fn publish_128(fields: &payloads_16::TransactionFeePaidWithAlpha) -> EventRecord {
    let payloads_16::TransactionFeePaidWithAlpha { who, netuid, alpha_fee, tao_amount } = *fields;
    EventRecord {
        kind: 128,
        padding: [0; 7],
        value: Payload {
            transaction_fee_paid_with_alpha: TransactionFeePaidWithAlpha {
                who,
                netuid,
                padding_alpha_fee: [0; 6],
                alpha_fee,
                tao_amount,
                padding: [0; if size_of::<usize>() == 4 { 208 } else { 376 }],
            },
        },
    }
}

/// The fixed C fields of the `BurnHalfLifeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BurnHalfLifeSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `burn_half_life` field of this event.
    pub burn_half_life: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<BurnHalfLifeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BurnHalfLifeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BurnHalfLifeSet` variant.
pub(crate) fn publish_129(fields: payloads_16::BurnHalfLifeSet) -> EventRecord {
    let payloads_16::BurnHalfLifeSet { netuid, burn_half_life } = fields;
    EventRecord {
        kind: 129,
        padding: [0; 7],
        value: Payload {
            burn_half_life_set: BurnHalfLifeSet {
                netuid,
                burn_half_life,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `BurnIncreaseMultSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BurnIncreaseMultSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `burn_increase_mult` field of this event.
    pub burn_increase_mult: FixedU128,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 246 } else { 414 }],
}

const _: () = assert!(
    size_of::<BurnIncreaseMultSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BurnIncreaseMultSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BurnIncreaseMultSet` variant.
pub(crate) fn publish_130(fields: &payloads_16::BurnIncreaseMultSet) -> EventRecord {
    let payloads_16::BurnIncreaseMultSet { netuid, burn_increase_mult } = *fields;
    EventRecord {
        kind: 130,
        padding: [0; 7],
        value: Payload {
            burn_increase_mult_set: BurnIncreaseMultSet {
                netuid,
                burn_increase_mult,
                padding: [0; if size_of::<usize>() == 4 { 246 } else { 414 }],
            },
        },
    }
}
