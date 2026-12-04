//! The events of the `Proxy` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor_proxy::deposit_kind::DepositKind;
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::{self, ResultKind};

/// The events of the `Proxy` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `ProxyExecuted` variant.
    ProxyExecuted {
        /// The `result` field of this event.
        result: ResultKind,
    },
    /// The upstream `PureCreated` variant.
    PureCreated {
        /// The `pure` field of this event.
        pure: AccountId32,
        /// The `who` field of this event.
        who: AccountId32,
        /// The `proxy_type` field of this event.
        proxy_type: ProxyType,
        /// The `disambiguation_index` field of this event.
        disambiguation_index: u16,
    },
    /// The upstream `PureKilled` variant.
    PureKilled {
        /// The `pure` field of this event.
        pure: AccountId32,
        /// The `spawner` field of this event.
        spawner: AccountId32,
        /// The `proxy_type` field of this event.
        proxy_type: ProxyType,
        /// The `disambiguation_index` field of this event.
        disambiguation_index: u16,
    },
    /// The upstream `Announced` variant.
    Announced {
        /// The `real` field of this event.
        real: AccountId32,
        /// The `proxy` field of this event.
        proxy: AccountId32,
        /// The `call_hash` field of this event.
        call_hash: h256::H256,
    },
    /// The upstream `ProxyAdded` variant.
    ProxyAdded {
        /// The `delegator` field of this event.
        delegator: AccountId32,
        /// The `delegatee` field of this event.
        delegatee: AccountId32,
        /// The `proxy_type` field of this event.
        proxy_type: ProxyType,
        /// The `delay` field of this event.
        delay: u32,
    },
    /// The upstream `ProxyRemoved` variant.
    ProxyRemoved {
        /// The `delegator` field of this event.
        delegator: AccountId32,
        /// The `delegatee` field of this event.
        delegatee: AccountId32,
        /// The `proxy_type` field of this event.
        proxy_type: ProxyType,
        /// The `delay` field of this event.
        delay: u32,
    },
    /// The upstream `DepositPoked` variant.
    DepositPoked {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `kind` field of this event.
        kind: DepositKind,
        /// The `old_deposit` field of this event.
        old_deposit: TaoBalance,
        /// The `new_deposit` field of this event.
        new_deposit: TaoBalance,
    },
    /// The upstream `RealPaysFeeSet` variant.
    RealPaysFeeSet {
        /// The `real` field of this event.
        real: AccountId32,
        /// The `delegate` field of this event.
        delegate: AccountId32,
        /// The `pays_fee` field of this event.
        pays_fee: u8,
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
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `ProxyExecuted`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (result, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
    Ok((Event::ProxyExecuted { result }, rest))
}

/// Reads the fields of `PureCreated`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (pure, rest) = AccountId32::decode(rest)?;
    let (who, rest) = AccountId32::decode(rest)?;
    let (proxy_type, rest) = ProxyType::read(rest)?;
    let (disambiguation_index, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::PureCreated { pure, who, proxy_type, disambiguation_index }, rest))
}

/// Reads the fields of `PureKilled`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (pure, rest) = AccountId32::decode(rest)?;
    let (spawner, rest) = AccountId32::decode(rest)?;
    let (proxy_type, rest) = ProxyType::read(rest)?;
    let (disambiguation_index, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::PureKilled { pure, spawner, proxy_type, disambiguation_index }, rest))
}

/// Reads the fields of `Announced`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (real, rest) = AccountId32::decode(rest)?;
    let (proxy, rest) = AccountId32::decode(rest)?;
    let (call_hash, rest) = h256::H256::decode(rest)?;
    Ok((Event::Announced { real, proxy, call_hash }, rest))
}

/// Reads the fields of `ProxyAdded`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (delegator, rest) = AccountId32::decode(rest)?;
    let (delegatee, rest) = AccountId32::decode(rest)?;
    let (proxy_type, rest) = ProxyType::read(rest)?;
    let (delay, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ProxyAdded { delegator, delegatee, proxy_type, delay }, rest))
}

/// Reads the fields of `ProxyRemoved`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (delegator, rest) = AccountId32::decode(rest)?;
    let (delegatee, rest) = AccountId32::decode(rest)?;
    let (proxy_type, rest) = ProxyType::read(rest)?;
    let (delay, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ProxyRemoved { delegator, delegatee, proxy_type, delay }, rest))
}

/// Reads the fields of `DepositPoked`.
fn read_6(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (kind, rest) = DepositKind::read(rest)?;
    let (old_deposit, rest) = TaoBalance::decode(rest)?;
    let (new_deposit, rest) = TaoBalance::decode(rest)?;
    Ok((Event::DepositPoked { who, kind, old_deposit, new_deposit }, rest))
}

/// Reads the fields of `RealPaysFeeSet`.
fn read_7(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (real, rest) = AccountId32::decode(rest)?;
    let (delegate, rest) = AccountId32::decode(rest)?;
    let (pays_fee, rest) = fixed::boolean(rest)?;
    Ok((Event::RealPaysFeeSet { real, delegate, pays_fee }, rest))
}
