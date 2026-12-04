//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The fields of the upstream `HotkeyDisassociated` variant.
#[derive(Debug, Clone, Copy)]
pub struct HotkeyDisassociated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
}
