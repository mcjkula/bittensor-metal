//! The type `pallet_subtensor_proxy.ProxyDefinition`.

use runtime_interface::registry::pallet_subtensor_proxy::proxy_definition::ProxyDefinition;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;

/// The fixed C fields of the `ProxyDefinitionRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ProxyDefinitionRecord {
    /// The `delegate` field of this event.
    pub delegate: AccountId32,
    /// The `proxy_type` field of this event.
    pub proxy_type: ProxyType,
    /// The initialized bytes before `delay`.
    pub padding_delay: [u8; 3],
    /// The `delay` field of this event.
    pub delay: u32,
}

const _: () = assert!(
    size_of::<ProxyDefinitionRecord>() == 40 && align_of::<ProxyDefinitionRecord>() == 4,
    "the initialized payload"
);

impl From<ProxyDefinition> for ProxyDefinitionRecord {
    fn from(decoded: ProxyDefinition) -> Self {
        let ProxyDefinition { delegate, proxy_type, delay } = decoded;
        Self { delegate, proxy_type, padding_delay: [0; 3], delay }
    }
}
