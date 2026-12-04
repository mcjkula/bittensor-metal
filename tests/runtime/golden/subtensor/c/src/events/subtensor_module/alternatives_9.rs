//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_11, payloads_12};
use runtime_interface::registry::primitive_types::h160;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;

/// The fixed C fields of the `BatchWeightItemFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BatchWeightItemFailed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<BatchWeightItemFailed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BatchWeightItemFailed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BatchWeightItemFailed` variant.
pub(crate) fn publish_91(fields: payloads_11::BatchWeightItemFailed) -> EventRecord {
    let payloads_11::BatchWeightItemFailed { field_0, field_1 } = fields;
    EventRecord {
        kind: 91,
        padding: [0; 7],
        value: Payload {
            batch_weight_item_failed: BatchWeightItemFailed {
                field_0,
                field_1: DispatchErrorRecord::from(field_1),
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeTransferred` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeTransferred {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: AccountId32,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The initialized bytes before `field_5`.
    pub padding_field_5: [u8; 4],
    /// The `field_5` field of this event.
    pub field_5: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 152 } else { 320 }],
}

const _: () = assert!(
    size_of::<StakeTransferred>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeTransferred>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeTransferred` variant.
pub(crate) fn publish_92(fields: &payloads_11::StakeTransferred) -> EventRecord {
    let payloads_11::StakeTransferred { field_0, field_1, field_2, field_3, field_4, field_5 } =
        *fields;
    EventRecord {
        kind: 92,
        padding: [0; 7],
        value: Payload {
            stake_transferred: StakeTransferred {
                field_0,
                field_1,
                field_2,
                field_3,
                field_4,
                padding_field_5: [0; 4],
                field_5,
                padding: [0; if size_of::<usize>() == 4 { 152 } else { 320 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeSwapped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeSwapped {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: NetUid,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
    /// The initialized bytes before `field_4`.
    pub padding_field_4: [u8; 4],
    /// The `field_4` field of this event.
    pub field_4: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 184 } else { 352 }],
}

const _: () = assert!(
    size_of::<StakeSwapped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeSwapped>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeSwapped` variant.
pub(crate) fn publish_93(fields: &payloads_11::StakeSwapped) -> EventRecord {
    let payloads_11::StakeSwapped { field_0, field_1, field_2, field_3, field_4 } = *fields;
    EventRecord {
        kind: 93,
        padding: [0; 7],
        value: Payload {
            stake_swapped: StakeSwapped {
                field_0,
                field_1,
                field_2,
                field_3,
                padding_field_4: [0; 4],
                field_4,
                padding: [0; if size_of::<usize>() == 4 { 184 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `TransferToggle` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TransferToggle {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<TransferToggle>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TransferToggle>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TransferToggle` variant.
pub(crate) fn publish_94(fields: payloads_11::TransferToggle) -> EventRecord {
    let payloads_11::TransferToggle { field_0, field_1 } = fields;
    EventRecord {
        kind: 94,
        padding: [0; 7],
        value: Payload {
            transfer_toggle: TransferToggle {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetOwnerHotkeySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetOwnerHotkeySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<SubnetOwnerHotkeySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetOwnerHotkeySet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetOwnerHotkeySet` variant.
pub(crate) fn publish_95(fields: &payloads_11::SubnetOwnerHotkeySet) -> EventRecord {
    let payloads_11::SubnetOwnerHotkeySet { field_0, field_1 } = *fields;
    EventRecord {
        kind: 95,
        padding: [0; 7],
        value: Payload {
            subnet_owner_hotkey_set: SubnetOwnerHotkeySet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

/// The fixed C fields of the `FirstEmissionBlockNumberSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct FirstEmissionBlockNumberSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<FirstEmissionBlockNumberSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<FirstEmissionBlockNumberSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `FirstEmissionBlockNumberSet` variant.
pub(crate) fn publish_96(fields: payloads_12::FirstEmissionBlockNumberSet) -> EventRecord {
    let payloads_12::FirstEmissionBlockNumberSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 96,
        padding: [0; 7],
        value: Payload {
            first_emission_block_number_set: FirstEmissionBlockNumberSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `AlphaRecycled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AlphaRecycled {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: AlphaBalance,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 190 } else { 358 }],
}

const _: () = assert!(
    size_of::<AlphaRecycled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AlphaRecycled>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AlphaRecycled` variant.
pub(crate) fn publish_97(fields: &payloads_12::AlphaRecycled) -> EventRecord {
    let payloads_12::AlphaRecycled { field_0, field_1, field_2, field_3 } = *fields;
    EventRecord {
        kind: 97,
        padding: [0; 7],
        value: Payload {
            alpha_recycled: AlphaRecycled {
                field_0,
                field_1,
                field_2,
                field_3,
                padding: [0; if size_of::<usize>() == 4 { 190 } else { 358 }],
            },
        },
    }
}

/// The fixed C fields of the `AlphaBurned` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AlphaBurned {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: AlphaBalance,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 190 } else { 358 }],
}

const _: () = assert!(
    size_of::<AlphaBurned>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AlphaBurned>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AlphaBurned` variant.
pub(crate) fn publish_98(fields: &payloads_12::AlphaBurned) -> EventRecord {
    let payloads_12::AlphaBurned { field_0, field_1, field_2, field_3 } = *fields;
    EventRecord {
        kind: 98,
        padding: [0; 7],
        value: Payload {
            alpha_burned: AlphaBurned {
                field_0,
                field_1,
                field_2,
                field_3,
                padding: [0; if size_of::<usize>() == 4 { 190 } else { 358 }],
            },
        },
    }
}

/// The fixed C fields of the `EvmKeyAssociated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct EvmKeyAssociated {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `evm_key` field of this event.
    pub evm_key: h160::H160,
    /// The initialized bytes before `block_associated`.
    pub padding_block_associated: [u8; 2],
    /// The `block_associated` field of this event.
    pub block_associated: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 200 } else { 368 }],
}

const _: () = assert!(
    size_of::<EvmKeyAssociated>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<EvmKeyAssociated>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `EvmKeyAssociated` variant.
pub(crate) fn publish_99(fields: &payloads_12::EvmKeyAssociated) -> EventRecord {
    let payloads_12::EvmKeyAssociated { netuid, hotkey, evm_key, block_associated } = *fields;
    EventRecord {
        kind: 99,
        padding: [0; 7],
        value: Payload {
            evm_key_associated: EvmKeyAssociated {
                netuid,
                hotkey,
                evm_key,
                padding_block_associated: [0; 2],
                block_associated,
                padding: [0; if size_of::<usize>() == 4 { 200 } else { 368 }],
            },
        },
    }
}

/// The fixed C fields of the `CRV3WeightsRevealed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Crv3WeightsRevealed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<Crv3WeightsRevealed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<Crv3WeightsRevealed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `CRV3WeightsRevealed` variant.
pub(crate) fn publish_100(fields: &payloads_12::Crv3WeightsRevealed) -> EventRecord {
    let payloads_12::Crv3WeightsRevealed { field_0, field_1 } = *fields;
    EventRecord {
        kind: 100,
        padding: [0; 7],
        value: Payload {
            crv3_weights_revealed: Crv3WeightsRevealed {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}
