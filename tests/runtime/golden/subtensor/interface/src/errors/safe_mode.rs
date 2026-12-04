//! The errors of the `SafeMode` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_safe_mode::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `SafeMode` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}
