//! The type `pallet_subtensor_proxy.ProxyDefinition`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;

/// The decoded fields of `pallet_subtensor_proxy.ProxyDefinition`.
#[derive(Debug, Clone, Copy)]
pub struct ProxyDefinition {
    /// The `delegate` field of this event.
    pub delegate: AccountId32,
    /// The `proxy_type` field of this event.
    pub proxy_type: ProxyType,
    /// The `delay` field of this event.
    pub delay: u32,
}

impl ProxyDefinition {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (delegate, rest) = AccountId32::decode(rest)?;
        let (proxy_type, rest) = ProxyType::read(rest)?;
        let (delay, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { delegate, proxy_type, delay }, rest))
    }
}
