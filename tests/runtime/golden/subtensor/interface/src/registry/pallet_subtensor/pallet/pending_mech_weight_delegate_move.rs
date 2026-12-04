//! The type `PendingMechWeightDelegateMove`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};

/// The decoded `PendingMechWeightDelegateMove`.
#[derive(Debug, Clone, Copy)]
pub struct PendingMechWeightDelegateMove {
    /// The decoded `uid` field.
    pub uid: u16,
    /// The decoded `destination` field.
    pub destination: AccountId32,
    /// The decoded `delegate` field.
    pub delegate: Option<AccountId32>,
}

impl PendingMechWeightDelegateMove {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_uid, rest) = fixed::scalar::<u16>(rest)?;
        let (decoded_destination, rest) = AccountId32::decode(rest)?;
        let (decoded_delegate, rest) = account_id32::read_optional(rest)?;
        Ok((
            Self { uid: decoded_uid, destination: decoded_destination, delegate: decoded_delegate },
            rest,
        ))
    }
}
