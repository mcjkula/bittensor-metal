//! The events of the `LimitOrders` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_limit_orders::order_side::OrderSide;
use crate::registry::pallet_limit_orders::order_type::OrderType;
use crate::registry::pallet_limit_orders::v2::linked_asset::{self, LinkedAsset};
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error::{self, DispatchError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The events of the `LimitOrders` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `OrderExecuted` variant.
    OrderExecuted {
        /// The `order_id` field of this event.
        order_id: h256::H256,
        /// The `signer` field of this event.
        signer: AccountId32,
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `order_type` field of this event.
        order_type: OrderType,
        /// The `amount_in` field of this event.
        amount_in: u64,
        /// The `amount_out` field of this event.
        amount_out: u64,
    },
    /// The upstream `OrderSkipped` variant.
    OrderSkipped {
        /// The `order_id` field of this event.
        order_id: h256::H256,
        /// The `reason` field of this event.
        reason: DispatchError,
    },
    /// The upstream `OrderCancelled` variant.
    OrderCancelled {
        /// The `order_id` field of this event.
        order_id: h256::H256,
        /// The `signer` field of this event.
        signer: AccountId32,
    },
    /// The upstream `GroupExecutionSummary` variant.
    GroupExecutionSummary {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `net_side` field of this event.
        net_side: OrderSide,
        /// The `net_amount` field of this event.
        net_amount: u64,
        /// The `actual_out` field of this event.
        actual_out: u64,
        /// The `executed_count` field of this event.
        executed_count: u32,
    },
    /// The upstream `LimitOrdersPalletStatusChanged` variant.
    LimitOrdersPalletStatusChanged {
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `LinkedOutputRecorded` variant.
    LinkedOutputRecorded {
        /// The `order_id` field of this event.
        order_id: h256::H256,
        /// The `signer` field of this event.
        signer: AccountId32,
        /// The `asset` field of this event.
        asset: LinkedAsset,
        /// The `total` field of this event.
        total: u64,
        /// The `expires_at` field of this event.
        expires_at: u64,
    },
    /// The upstream `LinkedOutputConsumed` variant.
    LinkedOutputConsumed {
        /// The `provider` field of this event.
        provider: h256::H256,
        /// The `consumer` field of this event.
        consumer: h256::H256,
        /// The `amount` field of this event.
        amount: u64,
        /// The `undrawn` field of this event.
        undrawn: u64,
    },
    /// The upstream `LinkedOutputPruned` variant.
    LinkedOutputPruned {
        /// The `order_id` field of this event.
        order_id: h256::H256,
        /// The `total` field of this event.
        total: u64,
    },
    /// The upstream `OrderApproved` variant.
    OrderApproved {
        /// The `order_id` field of this event.
        order_id: h256::H256,
        /// The `signer` field of this event.
        signer: AccountId32,
        /// The `nonce` field of this event.
        nonce: u64,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => read_0(rest),
        1 => read_1(rest),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        6 => read_6(rest),
        7 => read_7(rest),
        8 => read_8(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `OrderExecuted`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (order_id, rest) = h256::H256::decode(rest)?;
    let (signer, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (order_type, rest) = OrderType::read(rest)?;
    let (amount_in, rest) = fixed::scalar::<u64>(rest)?;
    let (amount_out, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::OrderExecuted { order_id, signer, netuid, order_type, amount_in, amount_out }, rest))
}

/// Reads the fields of `OrderSkipped`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (order_id, rest) = h256::H256::decode(rest)?;
    let (reason, rest) = dispatch_error::read(rest)?;
    Ok((Event::OrderSkipped { order_id, reason }, rest))
}

/// Reads the fields of `OrderCancelled`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (order_id, rest) = h256::H256::decode(rest)?;
    let (signer, rest) = AccountId32::decode(rest)?;
    Ok((Event::OrderCancelled { order_id, signer }, rest))
}

/// Reads the fields of `GroupExecutionSummary`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (net_side, rest) = OrderSide::read(rest)?;
    let (net_amount, rest) = fixed::scalar::<u64>(rest)?;
    let (actual_out, rest) = fixed::scalar::<u64>(rest)?;
    let (executed_count, rest) = fixed::scalar::<u32>(rest)?;
    Ok((
        Event::GroupExecutionSummary { netuid, net_side, net_amount, actual_out, executed_count },
        rest,
    ))
}

/// Reads the fields of `LimitOrdersPalletStatusChanged`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::LimitOrdersPalletStatusChanged { enabled }, rest))
}

/// Reads the fields of `LinkedOutputRecorded`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (order_id, rest) = h256::H256::decode(rest)?;
    let (signer, rest) = AccountId32::decode(rest)?;
    let (asset, rest) = linked_asset::read(rest)?;
    let (total, rest) = fixed::scalar::<u64>(rest)?;
    let (expires_at, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::LinkedOutputRecorded { order_id, signer, asset, total, expires_at }, rest))
}

/// Reads the fields of `LinkedOutputConsumed`.
fn read_6(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (provider, rest) = h256::H256::decode(rest)?;
    let (consumer, rest) = h256::H256::decode(rest)?;
    let (amount, rest) = fixed::scalar::<u64>(rest)?;
    let (undrawn, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::LinkedOutputConsumed { provider, consumer, amount, undrawn }, rest))
}

/// Reads the fields of `LinkedOutputPruned`.
fn read_7(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (order_id, rest) = h256::H256::decode(rest)?;
    let (total, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::LinkedOutputPruned { order_id, total }, rest))
}

/// Reads the fields of `OrderApproved`.
fn read_8(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (order_id, rest) = h256::H256::decode(rest)?;
    let (signer, rest) = AccountId32::decode(rest)?;
    let (nonce, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::OrderApproved { order_id, signer, nonce }, rest))
}
