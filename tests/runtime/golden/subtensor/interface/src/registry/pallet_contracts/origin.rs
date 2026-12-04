//! The type `pallet_contracts.Origin`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The SCALE variants of `pallet_contracts.Origin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The upstream `Root` variant.
    Root,
    /// The upstream `Signed` variant.
    Signed {
        /// The `value` field of this event.
        value: AccountId32,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(Origin, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((Origin::Root, rest)),
        1 => {
            let (value, rest) = AccountId32::decode(rest)?;
            Ok((Origin::Signed { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
