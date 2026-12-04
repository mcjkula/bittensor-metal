//! The errors of the `AdminUtils` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_admin_utils::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `AdminUtils` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}
