//! The events of the `LimitOrders` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::limit_orders::{self, Event};
use runtime_interface::registry::pallet_limit_orders::order_side::OrderSide;
use runtime_interface::registry::pallet_limit_orders::order_type::OrderType;
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::registry::pallet_limit_orders::v2::linked_asset::LinkedAssetRecord;
use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;
use crate::{decode, status};

/// The fixed C fields of the `OrderExecuted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OrderExecuted {
    /// The `order_id` field of this event.
    pub order_id: h256::H256,
    /// The `signer` field of this event.
    pub signer: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `order_type` field of this event.
    pub order_type: OrderType,
    /// The initialized bytes before `amount_in`.
    pub padding_amount_in: [u8; 5],
    /// The `amount_in` field of this event.
    pub amount_in: u64,
    /// The `amount_out` field of this event.
    pub amount_out: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<OrderExecuted>() == 120 && align_of::<OrderExecuted>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `OrderSkipped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OrderSkipped {
    /// The `order_id` field of this event.
    pub order_id: h256::H256,
    /// The `reason` field of this event.
    pub reason: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 82],
}

const _: () = assert!(
    size_of::<OrderSkipped>() == 120 && align_of::<OrderSkipped>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `OrderCancelled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OrderCancelled {
    /// The `order_id` field of this event.
    pub order_id: h256::H256,
    /// The `signer` field of this event.
    pub signer: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 56],
}

const _: () = assert!(
    size_of::<OrderCancelled>() == 120 && align_of::<OrderCancelled>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `GroupExecutionSummary` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GroupExecutionSummary {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `net_side` field of this event.
    pub net_side: OrderSide,
    /// The initialized bytes before `net_amount`.
    pub padding_net_amount: [u8; 5],
    /// The `net_amount` field of this event.
    pub net_amount: u64,
    /// The `actual_out` field of this event.
    pub actual_out: u64,
    /// The `executed_count` field of this event.
    pub executed_count: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 92],
}

const _: () = assert!(
    size_of::<GroupExecutionSummary>() == 120 && align_of::<GroupExecutionSummary>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `LimitOrdersPalletStatusChanged` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LimitOrdersPalletStatusChanged {
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 119],
}

const _: () = assert!(
    size_of::<LimitOrdersPalletStatusChanged>() == 120
        && align_of::<LimitOrdersPalletStatusChanged>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `LinkedOutputRecorded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LinkedOutputRecorded {
    /// The `order_id` field of this event.
    pub order_id: h256::H256,
    /// The `signer` field of this event.
    pub signer: AccountId32,
    /// The `asset` field of this event.
    pub asset: LinkedAssetRecord,
    /// The initialized bytes before `total`.
    pub padding_total: [u8; 4],
    /// The `total` field of this event.
    pub total: u64,
    /// The `expires_at` field of this event.
    pub expires_at: u64,
}

const _: () = assert!(
    size_of::<LinkedOutputRecorded>() == 120 && align_of::<LinkedOutputRecorded>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `LinkedOutputConsumed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LinkedOutputConsumed {
    /// The `provider` field of this event.
    pub provider: h256::H256,
    /// The `consumer` field of this event.
    pub consumer: h256::H256,
    /// The `amount` field of this event.
    pub amount: u64,
    /// The `undrawn` field of this event.
    pub undrawn: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<LinkedOutputConsumed>() == 120 && align_of::<LinkedOutputConsumed>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `LinkedOutputPruned` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LinkedOutputPruned {
    /// The `order_id` field of this event.
    pub order_id: h256::H256,
    /// The `total` field of this event.
    pub total: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 80],
}

const _: () = assert!(
    size_of::<LinkedOutputPruned>() == 120 && align_of::<LinkedOutputPruned>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `OrderApproved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OrderApproved {
    /// The `order_id` field of this event.
    pub order_id: h256::H256,
    /// The `signer` field of this event.
    pub signer: AccountId32,
    /// The `nonce` field of this event.
    pub nonce: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 48],
}

const _: () = assert!(
    size_of::<OrderApproved>() == 120 && align_of::<OrderApproved>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `OrderExecuted` payload.
    pub order_executed: OrderExecuted,
    /// The `OrderSkipped` payload.
    pub order_skipped: OrderSkipped,
    /// The `OrderCancelled` payload.
    pub order_cancelled: OrderCancelled,
    /// The `GroupExecutionSummary` payload.
    pub group_execution_summary: GroupExecutionSummary,
    /// The `LimitOrdersPalletStatusChanged` payload.
    pub limit_orders_pallet_status_changed: LimitOrdersPalletStatusChanged,
    /// The `LinkedOutputRecorded` payload.
    pub linked_output_recorded: LinkedOutputRecorded,
    /// The `LinkedOutputConsumed` payload.
    pub linked_output_consumed: LinkedOutputConsumed,
    /// The `LinkedOutputPruned` payload.
    pub linked_output_pruned: LinkedOutputPruned,
    /// The `OrderApproved` payload.
    pub order_approved: OrderApproved,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 120],
}

const _: () = assert!(
    size_of::<Payload>() == 120 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 128
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::limit_orders::Event variant"
    )]
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::OrderExecuted {
                order_id,
                signer,
                netuid,
                order_type,
                amount_in,
                amount_out,
            } => (
                0,
                Payload {
                    order_executed: OrderExecuted {
                        order_id,
                        signer,
                        netuid,
                        order_type,
                        padding_amount_in: [0; 5],
                        amount_in,
                        amount_out,
                        padding: [0; 32],
                    },
                },
            ),
            Event::OrderSkipped { order_id, reason } => (
                1,
                Payload {
                    order_skipped: OrderSkipped {
                        order_id,
                        reason: DispatchErrorRecord::from(reason),
                        padding: [0; 82],
                    },
                },
            ),
            Event::OrderCancelled { order_id, signer } => (
                2,
                Payload { order_cancelled: OrderCancelled { order_id, signer, padding: [0; 56] } },
            ),
            Event::GroupExecutionSummary {
                netuid,
                net_side,
                net_amount,
                actual_out,
                executed_count,
            } => (
                3,
                Payload {
                    group_execution_summary: GroupExecutionSummary {
                        netuid,
                        net_side,
                        padding_net_amount: [0; 5],
                        net_amount,
                        actual_out,
                        executed_count,
                        padding: [0; 92],
                    },
                },
            ),
            Event::LimitOrdersPalletStatusChanged { enabled } => (
                4,
                Payload {
                    limit_orders_pallet_status_changed: LimitOrdersPalletStatusChanged {
                        enabled,
                        padding: [0; 119],
                    },
                },
            ),
            Event::LinkedOutputRecorded { order_id, signer, asset, total, expires_at } => (
                5,
                Payload {
                    linked_output_recorded: LinkedOutputRecorded {
                        order_id,
                        signer,
                        asset: LinkedAssetRecord::from(asset),
                        padding_total: [0; 4],
                        total,
                        expires_at,
                    },
                },
            ),
            Event::LinkedOutputConsumed { provider, consumer, amount, undrawn } => (
                6,
                Payload {
                    linked_output_consumed: LinkedOutputConsumed {
                        provider,
                        consumer,
                        amount,
                        undrawn,
                        padding: [0; 40],
                    },
                },
            ),
            Event::LinkedOutputPruned { order_id, total } => (
                7,
                Payload {
                    linked_output_pruned: LinkedOutputPruned { order_id, total, padding: [0; 80] },
                },
            ),
            Event::OrderApproved { order_id, signer, nonce } => (
                8,
                Payload {
                    order_approved: OrderApproved { order_id, signer, nonce, padding: [0; 48] },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `LimitOrders` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_limit_orders_decode(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the event.
///
/// # Safety
///
/// The caller lends the input and writable event.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable event.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            limit_orders::decode(input).map(EventRecord::from)
        })
    }
}
