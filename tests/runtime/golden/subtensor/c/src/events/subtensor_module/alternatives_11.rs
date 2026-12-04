//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_13, payloads_14, payloads_15};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::sequence::Cursor;

/// The fixed C fields of the `IncentiveAlphaEmittedToMiners` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct IncentiveAlphaEmittedToMiners {
    /// The `netuid` field of this event.
    pub netuid: NetUidStorageIndex,
    /// The initialized bytes before `emissions`.
    pub padding_emissions: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `emissions` field of this event.
    pub emissions: Cursor<58>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 240 } else { 384 }],
}

const _: () = assert!(
    size_of::<IncentiveAlphaEmittedToMiners>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<IncentiveAlphaEmittedToMiners>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `IncentiveAlphaEmittedToMiners` variant.
pub(crate) fn publish_111(fields: &payloads_13::IncentiveAlphaEmittedToMiners<'_>) -> EventRecord {
    let payloads_13::IncentiveAlphaEmittedToMiners { netuid, emissions } = *fields;
    EventRecord {
        kind: 111,
        padding: [0; 7],
        value: Payload {
            incentive_alpha_emitted_to_miners: IncentiveAlphaEmittedToMiners {
                netuid,
                padding_emissions: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                emissions: Cursor::<58>::start_counted(&emissions.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 240 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `MinAllowedUidsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinAllowedUidsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MinAllowedUidsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinAllowedUidsSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinAllowedUidsSet` variant.
pub(crate) fn publish_112(fields: payloads_14::MinAllowedUidsSet) -> EventRecord {
    let payloads_14::MinAllowedUidsSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 112,
        padding: [0; 7],
        value: Payload {
            min_allowed_uids_set: MinAllowedUidsSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `AutoStakeDestinationSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AutoStakeDestinationSet {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 198 } else { 366 }],
}

const _: () = assert!(
    size_of::<AutoStakeDestinationSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AutoStakeDestinationSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AutoStakeDestinationSet` variant.
pub(crate) fn publish_113(fields: &payloads_14::AutoStakeDestinationSet) -> EventRecord {
    let payloads_14::AutoStakeDestinationSet { coldkey, netuid, hotkey } = *fields;
    EventRecord {
        kind: 113,
        padding: [0; 7],
        value: Payload {
            auto_stake_destination_set: AutoStakeDestinationSet {
                coldkey,
                netuid,
                hotkey,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `MinNonImmuneUidsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinNonImmuneUidsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MinNonImmuneUidsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinNonImmuneUidsSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinNonImmuneUidsSet` variant.
pub(crate) fn publish_114(fields: payloads_14::MinNonImmuneUidsSet) -> EventRecord {
    let payloads_14::MinNonImmuneUidsSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 114,
        padding: [0; 7],
        value: Payload {
            min_non_immune_uids_set: MinNonImmuneUidsSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `RootClaimed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RootClaimed {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 224 } else { 392 }],
}

const _: () = assert!(
    size_of::<RootClaimed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RootClaimed>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RootClaimed` variant.
pub(crate) fn publish_115(fields: &payloads_14::RootClaimed) -> EventRecord {
    let payloads_14::RootClaimed { coldkey, tao } = *fields;
    EventRecord {
        kind: 115,
        padding: [0; 7],
        value: Payload {
            root_claimed: RootClaimed {
                coldkey,
                tao,
                padding: [0; if size_of::<usize>() == 4 { 224 } else { 392 }],
            },
        },
    }
}

/// The fixed C fields of the `BasketDeposited` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketDeposited {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `shares` field of this event.
    pub shares: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<BasketDeposited>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BasketDeposited>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BasketDeposited` variant.
pub(crate) fn publish_116(fields: &payloads_14::BasketDeposited) -> EventRecord {
    let payloads_14::BasketDeposited { hotkey, tao, shares } = *fields;
    EventRecord {
        kind: 116,
        padding: [0; 7],
        value: Payload {
            basket_deposited: BasketDeposited {
                hotkey,
                tao,
                shares,
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `BasketStakedIn` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketStakedIn {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The `shares` field of this event.
    pub shares: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 176 } else { 344 }],
}

const _: () = assert!(
    size_of::<BasketStakedIn>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BasketStakedIn>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BasketStakedIn` variant.
pub(crate) fn publish_117(fields: &payloads_14::BasketStakedIn) -> EventRecord {
    let payloads_14::BasketStakedIn { hotkey, coldkey, tao, value, shares } = *fields;
    EventRecord {
        kind: 117,
        padding: [0; 7],
        value: Payload {
            basket_staked_in: BasketStakedIn {
                hotkey,
                coldkey,
                tao,
                value,
                shares,
                padding: [0; if size_of::<usize>() == 4 { 176 } else { 344 }],
            },
        },
    }
}

/// The fixed C fields of the `BasketClaimed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketClaimed {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 192 } else { 360 }],
}

const _: () = assert!(
    size_of::<BasketClaimed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BasketClaimed>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BasketClaimed` variant.
pub(crate) fn publish_118(fields: &payloads_14::BasketClaimed) -> EventRecord {
    let payloads_14::BasketClaimed { hotkey, coldkey, tao } = *fields;
    EventRecord {
        kind: 118,
        padding: [0; 7],
        value: Payload {
            basket_claimed: BasketClaimed {
                hotkey,
                coldkey,
                tao,
                padding: [0; if size_of::<usize>() == 4 { 192 } else { 360 }],
            },
        },
    }
}

/// The fixed C fields of the `BasketHoldingConverted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketHoldingConverted {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `tao`.
    pub padding_tao: [u8; 6],
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<BasketHoldingConverted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BasketHoldingConverted>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BasketHoldingConverted` variant.
pub(crate) fn publish_119(fields: &payloads_14::BasketHoldingConverted) -> EventRecord {
    let payloads_14::BasketHoldingConverted { hotkey, netuid, tao } = *fields;
    EventRecord {
        kind: 119,
        padding: [0; 7],
        value: Payload {
            basket_holding_converted: BasketHoldingConverted {
                hotkey,
                netuid,
                padding_tao: [0; 6],
                tao,
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `VotingPowerTrackingEnabled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct VotingPowerTrackingEnabled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<VotingPowerTrackingEnabled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<VotingPowerTrackingEnabled>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `VotingPowerTrackingEnabled` variant.
pub(crate) fn publish_120(fields: payloads_15::VotingPowerTrackingEnabled) -> EventRecord {
    let payloads_15::VotingPowerTrackingEnabled { netuid } = fields;
    EventRecord {
        kind: 120,
        padding: [0; 7],
        value: Payload {
            voting_power_tracking_enabled: VotingPowerTrackingEnabled {
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}
