//! The type `Option`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::proxy::call_constraint::{self, CallConstraint};

/// The SCALE variants of `Option`.
#[expect(
    clippy::large_enum_variant,
    reason = "crate::registry::variants::subtensor_runtime_common_proxy_call_constraint_kind::read returns the decoded variant without allocation"
)]
#[derive(Debug, Clone, Copy)]
pub enum OptionKind<'input> {
    /// The upstream `None` variant.
    None,
    /// The upstream `Some` variant.
    Some {
        /// The `value` field of this event.
        value: CallConstraint<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OptionKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((OptionKind::None, rest)),
        1 => {
            let (value, rest) = call_constraint::read(rest)?;
            Ok((OptionKind::Some { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
