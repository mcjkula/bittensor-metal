//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_20, payloads_21};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::OptionalGammaBalance;
use crate::sequence::Cursor;

/// The fixed C fields of the `GammaMoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaMoved {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: AccountId32,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: AccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: GammaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 152 } else { 320 }],
}

const _: () = assert!(
    size_of::<GammaMoved>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaMoved>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaMoved` variant.
pub(crate) fn publish_161(fields: &payloads_20::GammaMoved) -> EventRecord {
    let payloads_20::GammaMoved { netuid, coldkey, origin_hotkey, destination_hotkey, amount } =
        *fields;
    EventRecord {
        kind: 161,
        padding: [0; 7],
        value: Payload {
            gamma_moved: GammaMoved {
                netuid,
                coldkey,
                origin_hotkey,
                destination_hotkey,
                padding_amount: [0; 6],
                amount,
                padding: [0; if size_of::<usize>() == 4 { 152 } else { 320 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaDepositClosed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaDepositClosed {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 198 } else { 366 }],
}

const _: () = assert!(
    size_of::<GammaDepositClosed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaDepositClosed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaDepositClosed` variant.
pub(crate) fn publish_162(fields: &payloads_20::GammaDepositClosed) -> EventRecord {
    let payloads_20::GammaDepositClosed { netuid, coldkey, hotkey } = *fields;
    EventRecord {
        kind: 162,
        padding: [0; 7],
        value: Payload {
            gamma_deposit_closed: GammaDepositClosed {
                netuid,
                coldkey,
                hotkey,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaDepositSpenderSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaDepositSpenderSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `spender` field of this event.
    pub spender: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 166 } else { 334 }],
}

const _: () = assert!(
    size_of::<GammaDepositSpenderSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaDepositSpenderSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaDepositSpenderSet` variant.
pub(crate) fn publish_163(fields: &payloads_20::GammaDepositSpenderSet) -> EventRecord {
    let payloads_20::GammaDepositSpenderSet { netuid, coldkey, hotkey, spender } = *fields;
    EventRecord {
        kind: 163,
        padding: [0; 7],
        value: Payload {
            gamma_deposit_spender_set: GammaDepositSpenderSet {
                netuid,
                coldkey,
                hotkey,
                spender,
                padding: [0; if size_of::<usize>() == 4 { 166 } else { 334 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaDepositDailySpendCapSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaDepositDailySpendCapSet {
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
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 176 } else { 344 }],
}

const _: () = assert!(
    size_of::<GammaDepositDailySpendCapSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaDepositDailySpendCapSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaDepositDailySpendCapSet` variant.
pub(crate) fn publish_164(fields: &payloads_20::GammaDepositDailySpendCapSet) -> EventRecord {
    let payloads_20::GammaDepositDailySpendCapSet { netuid, coldkey, hotkey, daily_spend_cap } =
        *fields;
    EventRecord {
        kind: 164,
        padding: [0; 7],
        value: Payload {
            gamma_deposit_daily_spend_cap_set: GammaDepositDailySpendCapSet {
                netuid,
                coldkey,
                hotkey,
                padding_daily_spend_cap: [0; 6],
                daily_spend_cap: OptionalGammaBalance::from(daily_spend_cap),
                padding: [0; if size_of::<usize>() == 4 { 176 } else { 344 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaSpent` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaSpent {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `service` field of this event.
    pub service: AccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: GammaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 184 } else { 352 }],
}

const _: () = assert!(
    size_of::<GammaSpent>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaSpent>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaSpent` variant.
pub(crate) fn publish_165(fields: &payloads_20::GammaSpent) -> EventRecord {
    let payloads_20::GammaSpent { netuid, hotkey, service, amount } = *fields;
    EventRecord {
        kind: 165,
        padding: [0; 7],
        value: Payload {
            gamma_spent: GammaSpent {
                netuid,
                hotkey,
                service,
                padding_amount: [0; 6],
                amount,
                padding: [0; if size_of::<usize>() == 4 { 184 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaSpendSkipped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaSpendSkipped {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `spender` field of this event.
    pub spender: AccountId32,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: GammaBalance,
    /// The `reference` field of this event.
    pub reference: [u8; 32],
    /// The `reason` field of this event.
    pub reason: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 146 } else { 314 }],
}

const _: () = assert!(
    size_of::<GammaSpendSkipped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaSpendSkipped>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaSpendSkipped` variant.
pub(crate) fn publish_166(fields: &payloads_20::GammaSpendSkipped) -> EventRecord {
    let payloads_20::GammaSpendSkipped { netuid, hotkey, spender, amount, reference, reason } =
        *fields;
    EventRecord {
        kind: 166,
        padding: [0; 7],
        value: Payload {
            gamma_spend_skipped: GammaSpendSkipped {
                netuid,
                hotkey,
                spender,
                padding_amount: [0; 6],
                amount,
                reference,
                reason: DispatchErrorRecord::from(reason),
                padding: [0; if size_of::<usize>() == 4 { 146 } else { 314 }],
            },
        },
    }
}

/// The fixed C fields of the `ServiceSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ServiceSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `url`.
    pub padding_url: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `url` field of this event.
    pub url: Cursor<16>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 208 } else { 352 }],
}

const _: () = assert!(
    size_of::<ServiceSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ServiceSet>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `ServiceSet` variant.
pub(crate) fn publish_167(fields: &payloads_20::ServiceSet<'_>) -> EventRecord {
    let payloads_20::ServiceSet { netuid, hotkey, url } = *fields;
    EventRecord {
        kind: 167,
        padding: [0; 7],
        value: Payload {
            service_set: ServiceSet {
                netuid,
                hotkey,
                padding_url: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                url: Cursor::<16>::start_counted(&url.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 208 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `ServiceRemoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ServiceRemoved {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<ServiceRemoved>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ServiceRemoved>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ServiceRemoved` variant.
pub(crate) fn publish_168(fields: &payloads_21::ServiceRemoved) -> EventRecord {
    let payloads_21::ServiceRemoved { netuid, hotkey } = *fields;
    EventRecord {
        kind: 168,
        padding: [0; 7],
        value: Payload {
            service_removed: ServiceRemoved {
                netuid,
                hotkey,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetGammaEmissionSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetGammaEmissionSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `shares`.
    pub padding_shares: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `shares` field of this event.
    pub shares: Cursor<68>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 240 } else { 384 }],
}

const _: () = assert!(
    size_of::<SubnetGammaEmissionSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetGammaEmissionSet>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetGammaEmissionSet` variant.
pub(crate) fn publish_169(fields: &payloads_21::SubnetGammaEmissionSet<'_>) -> EventRecord {
    let payloads_21::SubnetGammaEmissionSet { netuid, shares } = *fields;
    EventRecord {
        kind: 169,
        padding: [0; 7],
        value: Payload {
            subnet_gamma_emission_set: SubnetGammaEmissionSet {
                netuid,
                padding_shares: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                shares: Cursor::<68>::start_counted(&shares.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 240 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaEmissionMinted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaEmissionMinted {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `target` field of this event.
    pub target: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `alpha_sold`.
    pub padding_alpha_sold: [u8; 4],
    /// The `alpha_sold` field of this event.
    pub alpha_sold: AlphaBalance,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The `gamma` field of this event.
    pub gamma: GammaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 152 } else { 320 }],
}

const _: () = assert!(
    size_of::<GammaEmissionMinted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaEmissionMinted>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaEmissionMinted` variant.
pub(crate) fn publish_170(fields: &payloads_21::GammaEmissionMinted) -> EventRecord {
    let payloads_21::GammaEmissionMinted {
        netuid,
        target,
        coldkey,
        hotkey,
        alpha_sold,
        tao,
        alpha,
        value,
        gamma,
    } = *fields;
    EventRecord {
        kind: 170,
        padding: [0; 7],
        value: Payload {
            gamma_emission_minted: GammaEmissionMinted {
                netuid,
                target,
                coldkey,
                hotkey,
                padding_alpha_sold: [0; 4],
                alpha_sold,
                tao,
                alpha,
                value,
                gamma,
                padding: [0; if size_of::<usize>() == 4 { 152 } else { 320 }],
            },
        },
    }
}
