//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_21, payloads_22};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::OptionalGammaBalance;

/// The fixed C fields of the `MaxTimelockedCommitsPerHotkeySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxTimelockedCommitsPerHotkeySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<MaxTimelockedCommitsPerHotkeySet>()
        == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxTimelockedCommitsPerHotkeySet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxTimelockedCommitsPerHotkeySet` variant.
pub(crate) fn publish_171(fields: payloads_21::MaxTimelockedCommitsPerHotkeySet) -> EventRecord {
    let payloads_21::MaxTimelockedCommitsPerHotkeySet { field_0, field_1 } = fields;
    EventRecord {
        kind: 171,
        padding: [0; 7],
        value: Payload {
            max_timelocked_commits_per_hotkey_set: MaxTimelockedCommitsPerHotkeySet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `MechWeightDelegateSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MechWeightDelegateSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `mecid` field of this event.
    pub mecid: MechId,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `delegate` field of this event.
    pub delegate: OptionalAccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 196 } else { 364 }],
}

const _: () = assert!(
    size_of::<MechWeightDelegateSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MechWeightDelegateSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MechWeightDelegateSet` variant.
pub(crate) fn publish_172(fields: &payloads_21::MechWeightDelegateSet) -> EventRecord {
    let payloads_21::MechWeightDelegateSet { netuid, mecid, hotkey, delegate } = *fields;
    EventRecord {
        kind: 172,
        padding: [0; 7],
        value: Payload {
            mech_weight_delegate_set: MechWeightDelegateSet {
                netuid,
                mecid,
                hotkey,
                delegate: OptionalAccountId32::from(delegate),
                padding: [0; if size_of::<usize>() == 4 { 196 } else { 364 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaDeposited` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaDeposited {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `daily_spend_cap`.
    pub padding_daily_spend_cap: [u8; 6],
    /// The `daily_spend_cap` field of this event.
    pub daily_spend_cap: OptionalGammaBalance,
    /// The `amount` field of this event.
    pub amount: GammaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 168 } else { 336 }],
}

const _: () = assert!(
    size_of::<GammaDeposited>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaDeposited>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaDeposited` variant.
pub(crate) fn publish_173(fields: &payloads_21::GammaDeposited) -> EventRecord {
    let payloads_21::GammaDeposited { netuid, coldkey, hotkey, daily_spend_cap, amount } = *fields;
    EventRecord {
        kind: 173,
        padding: [0; 7],
        value: Payload {
            gamma_deposited: GammaDeposited {
                netuid,
                coldkey,
                hotkey,
                padding_daily_spend_cap: [0; 6],
                daily_spend_cap: OptionalGammaBalance::from(daily_spend_cap),
                amount,
                padding: [0; if size_of::<usize>() == 4 { 168 } else { 336 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaWithdrawn` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaWithdrawn {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: GammaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 184 } else { 352 }],
}

const _: () = assert!(
    size_of::<GammaWithdrawn>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaWithdrawn>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaWithdrawn` variant.
pub(crate) fn publish_174(fields: &payloads_21::GammaWithdrawn) -> EventRecord {
    let payloads_21::GammaWithdrawn { netuid, coldkey, hotkey, amount } = *fields;
    EventRecord {
        kind: 174,
        padding: [0; 7],
        value: Payload {
            gamma_withdrawn: GammaWithdrawn {
                netuid,
                coldkey,
                hotkey,
                padding_amount: [0; 6],
                amount,
                padding: [0; if size_of::<usize>() == 4 { 184 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaTransferred` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaTransferred {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `origin_coldkey` field of this event.
    pub origin_coldkey: AccountId32,
    /// The `destination_coldkey` field of this event.
    pub destination_coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: OptionalAccountId32,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: OptionalAccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 4],
    /// The `amount` field of this event.
    pub amount: GammaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 120 } else { 288 }],
}

const _: () = assert!(
    size_of::<GammaTransferred>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaTransferred>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaTransferred` variant.
pub(crate) fn publish_175(fields: &payloads_21::GammaTransferred) -> EventRecord {
    let payloads_21::GammaTransferred {
        netuid,
        origin_coldkey,
        destination_coldkey,
        origin_hotkey,
        destination_hotkey,
        amount,
    } = *fields;
    EventRecord {
        kind: 175,
        padding: [0; 7],
        value: Payload {
            gamma_transferred: GammaTransferred {
                netuid,
                origin_coldkey,
                destination_coldkey,
                origin_hotkey: OptionalAccountId32::from(origin_hotkey),
                destination_hotkey: OptionalAccountId32::from(destination_hotkey),
                padding_amount: [0; 4],
                amount,
                padding: [0; if size_of::<usize>() == 4 { 120 } else { 288 }],
            },
        },
    }
}

/// The fixed C fields of the `HotkeyDisassociated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct HotkeyDisassociated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 200 } else { 368 }],
}

const _: () = assert!(
    size_of::<HotkeyDisassociated>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<HotkeyDisassociated>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `HotkeyDisassociated` variant.
pub(crate) fn publish_176(fields: &payloads_22::HotkeyDisassociated) -> EventRecord {
    let payloads_22::HotkeyDisassociated { coldkey, hotkey } = *fields;
    EventRecord {
        kind: 176,
        padding: [0; 7],
        value: Payload {
            hotkey_disassociated: HotkeyDisassociated {
                coldkey,
                hotkey,
                padding: [0; if size_of::<usize>() == 4 { 200 } else { 368 }],
            },
        },
    }
}
