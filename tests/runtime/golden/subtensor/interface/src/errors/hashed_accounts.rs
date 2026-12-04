//! The errors of the `HashedAccounts` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_hashed_accounts::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `HashedAccounts` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}
