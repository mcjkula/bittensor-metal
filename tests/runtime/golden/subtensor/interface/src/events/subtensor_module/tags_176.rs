//! The readers for tags 176 through 191.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_22::HotkeyDisassociated;
use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// Reads the payload of a tag from 176 through 191.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        176 => read_176(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `HotkeyDisassociated`.
fn read_176(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::HotkeyDisassociated(HotkeyDisassociated { coldkey, hotkey }), rest))
}
