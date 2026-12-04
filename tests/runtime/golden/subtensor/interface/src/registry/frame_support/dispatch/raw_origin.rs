//! The type `frame_support.dispatch.RawOrigin`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The SCALE variants of `frame_support.dispatch.RawOrigin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawOrigin {
    /// The upstream `Root` variant.
    Root,
    /// The upstream `Signed` variant.
    Signed {
        /// The `value` field of this event.
        value: AccountId32,
    },
    /// The upstream `None` variant.
    None,
    /// The upstream `Authorized` variant.
    Authorized,
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(RawOrigin, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((RawOrigin::Root, rest)),
        1 => {
            let (value, rest) = AccountId32::decode(rest)?;
            Ok((RawOrigin::Signed { value }, rest))
        }
        2 => Ok((RawOrigin::None, rest)),
        3 => Ok((RawOrigin::Authorized, rest)),
        _ => Err(DecodeError::InvalidTag),
    }
}
