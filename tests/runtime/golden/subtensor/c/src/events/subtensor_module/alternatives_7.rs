//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_8, payloads_9};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::sequence::Cursor;

/// The fixed C fields of the `ColdkeySwapAnnounced` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ColdkeySwapAnnounced {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `new_coldkey_hash` field of this event.
    pub new_coldkey_hash: h256::H256,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 200 } else { 368 }],
}

const _: () = assert!(
    size_of::<ColdkeySwapAnnounced>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ColdkeySwapAnnounced>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ColdkeySwapAnnounced` variant.
pub(crate) fn publish_70(fields: &payloads_8::ColdkeySwapAnnounced) -> EventRecord {
    let payloads_8::ColdkeySwapAnnounced { who, new_coldkey_hash } = *fields;
    EventRecord {
        kind: 70,
        padding: [0; 7],
        value: Payload {
            coldkey_swap_announced: ColdkeySwapAnnounced {
                who,
                new_coldkey_hash,
                padding: [0; if size_of::<usize>() == 4 { 200 } else { 368 }],
            },
        },
    }
}

/// The fixed C fields of the `ColdkeySwapReset` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ColdkeySwapReset {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 232 } else { 400 }],
}

const _: () = assert!(
    size_of::<ColdkeySwapReset>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ColdkeySwapReset>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ColdkeySwapReset` variant.
pub(crate) fn publish_71(fields: &payloads_8::ColdkeySwapReset) -> EventRecord {
    let payloads_8::ColdkeySwapReset { who } = *fields;
    EventRecord {
        kind: 71,
        padding: [0; 7],
        value: Payload {
            coldkey_swap_reset: ColdkeySwapReset {
                who,
                padding: [0; if size_of::<usize>() == 4 { 232 } else { 400 }],
            },
        },
    }
}

/// The fixed C fields of the `ColdkeySwapped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ColdkeySwapped {
    /// The `old_coldkey` field of this event.
    pub old_coldkey: AccountId32,
    /// The `new_coldkey` field of this event.
    pub new_coldkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 200 } else { 368 }],
}

const _: () = assert!(
    size_of::<ColdkeySwapped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ColdkeySwapped>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ColdkeySwapped` variant.
pub(crate) fn publish_72(fields: &payloads_9::ColdkeySwapped) -> EventRecord {
    let payloads_9::ColdkeySwapped { old_coldkey, new_coldkey } = *fields;
    EventRecord {
        kind: 72,
        padding: [0; 7],
        value: Payload {
            coldkey_swapped: ColdkeySwapped {
                old_coldkey,
                new_coldkey,
                padding: [0; if size_of::<usize>() == 4 { 200 } else { 368 }],
            },
        },
    }
}

/// The fixed C fields of the `ColdkeySwapDisputed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ColdkeySwapDisputed {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 232 } else { 400 }],
}

const _: () = assert!(
    size_of::<ColdkeySwapDisputed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ColdkeySwapDisputed>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ColdkeySwapDisputed` variant.
pub(crate) fn publish_73(fields: &payloads_9::ColdkeySwapDisputed) -> EventRecord {
    let payloads_9::ColdkeySwapDisputed { coldkey } = *fields;
    EventRecord {
        kind: 73,
        padding: [0; 7],
        value: Payload {
            coldkey_swap_disputed: ColdkeySwapDisputed {
                coldkey,
                padding: [0; if size_of::<usize>() == 4 { 232 } else { 400 }],
            },
        },
    }
}

/// The fixed C fields of the `AllBalanceUnstakedAndTransferredToNewColdkey` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AllBalanceUnstakedAndTransferredToNewColdkey {
    /// The `current_coldkey` field of this event.
    pub current_coldkey: AccountId32,
    /// The `new_coldkey` field of this event.
    pub new_coldkey: AccountId32,
    /// The `total_balance` field of this event.
    pub total_balance: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 192 } else { 360 }],
}

const _: () = assert!(
    size_of::<AllBalanceUnstakedAndTransferredToNewColdkey>()
        == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AllBalanceUnstakedAndTransferredToNewColdkey>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AllBalanceUnstakedAndTransferredToNewColdkey`
/// variant.
pub(crate) fn publish_74(
    fields: &payloads_9::AllBalanceUnstakedAndTransferredToNewColdkey,
) -> EventRecord {
    let payloads_9::AllBalanceUnstakedAndTransferredToNewColdkey {
        current_coldkey,
        new_coldkey,
        total_balance,
    } = *fields;
    EventRecord {
        kind: 74,
        padding: [0; 7],
        value: Payload {
            all_balance_unstaked_and_transferred_to_new_coldkey:
                AllBalanceUnstakedAndTransferredToNewColdkey {
                    current_coldkey,
                    new_coldkey,
                    total_balance,
                    padding: [0; if size_of::<usize>() == 4 { 192 } else { 360 }],
                },
        },
    }
}

/// The fixed C fields of the `ArbitrationPeriodExtended` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ArbitrationPeriodExtended {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 232 } else { 400 }],
}

const _: () = assert!(
    size_of::<ArbitrationPeriodExtended>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ArbitrationPeriodExtended>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ArbitrationPeriodExtended` variant.
pub(crate) fn publish_75(fields: &payloads_9::ArbitrationPeriodExtended) -> EventRecord {
    let payloads_9::ArbitrationPeriodExtended { coldkey } = *fields;
    EventRecord {
        kind: 75,
        padding: [0; 7],
        value: Payload {
            arbitration_period_extended: ArbitrationPeriodExtended {
                coldkey,
                padding: [0; if size_of::<usize>() == 4 { 232 } else { 400 }],
            },
        },
    }
}

/// The fixed C fields of the `SetChildrenScheduled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SetChildrenScheduled {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUid,
    /// The initialized bytes before `field_2`.
    pub padding_field_2: [u8; 6],
    /// The `field_2` field of this event.
    pub field_2: u64,
    /// The `field_3` field of this event.
    pub field_3: Cursor<50>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 196 } else { 344 }],
}

const _: () = assert!(
    size_of::<SetChildrenScheduled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SetChildrenScheduled>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SetChildrenScheduled` variant.
pub(crate) fn publish_76(fields: &payloads_9::SetChildrenScheduled<'_>) -> EventRecord {
    let payloads_9::SetChildrenScheduled { field_0, field_1, field_2, field_3 } = *fields;
    EventRecord {
        kind: 76,
        padding: [0; 7],
        value: Payload {
            set_children_scheduled: SetChildrenScheduled {
                field_0,
                field_1,
                padding_field_2: [0; 6],
                field_2,
                field_3: Cursor::<50>::start_counted(&field_3.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 196 } else { 344 }],
            },
        },
    }
}

/// The fixed C fields of the `SetChildren` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SetChildren {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUid,
    /// The initialized bytes before `field_2`.
    pub padding_field_2: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `field_2` field of this event.
    pub field_2: Cursor<50>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 208 } else { 352 }],
}

const _: () = assert!(
    size_of::<SetChildren>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SetChildren>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `SetChildren` variant.
pub(crate) fn publish_77(fields: &payloads_9::SetChildren<'_>) -> EventRecord {
    let payloads_9::SetChildren { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 77,
        padding: [0; 7],
        value: Payload {
            set_children: SetChildren {
                field_0,
                field_1,
                padding_field_2: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                field_2: Cursor::<50>::start_counted(&field_2.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 208 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `ChainIdentitySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ChainIdentitySet {
    /// The `value` field of this event.
    pub value: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 232 } else { 400 }],
}

const _: () = assert!(
    size_of::<ChainIdentitySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ChainIdentitySet>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ChainIdentitySet` variant.
pub(crate) fn publish_78(fields: &payloads_9::ChainIdentitySet) -> EventRecord {
    let payloads_9::ChainIdentitySet { value } = *fields;
    EventRecord {
        kind: 78,
        padding: [0; 7],
        value: Payload {
            chain_identity_set: ChainIdentitySet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 232 } else { 400 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetIdentitySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetIdentitySet {
    /// The `value` field of this event.
    pub value: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<SubnetIdentitySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetIdentitySet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetIdentitySet` variant.
pub(crate) fn publish_79(fields: payloads_9::SubnetIdentitySet) -> EventRecord {
    let payloads_9::SubnetIdentitySet { value } = fields;
    EventRecord {
        kind: 79,
        padding: [0; 7],
        value: Payload {
            subnet_identity_set: SubnetIdentitySet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}
