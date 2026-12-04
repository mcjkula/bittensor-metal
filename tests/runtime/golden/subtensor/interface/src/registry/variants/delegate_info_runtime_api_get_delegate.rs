//! The type `Option`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::rpc_info::delegate_info::delegate::Delegate;

/// The SCALE variants of `Option`.
#[expect(
    clippy::large_enum_variant,
    reason = "crate::registry::variants::delegate_info_runtime_api_get_delegate::read returns the decoded variant without allocation"
)]
#[derive(Debug, Clone, Copy)]
pub enum OptionKind<'input> {
    /// The upstream `None` variant.
    None,
    /// The upstream `Some` variant.
    Some {
        /// The `value` field of this event.
        value: Delegate<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OptionKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((OptionKind::None, rest)),
        1 => {
            let (value, rest) = Delegate::read(rest)?;
            Ok((OptionKind::Some { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
