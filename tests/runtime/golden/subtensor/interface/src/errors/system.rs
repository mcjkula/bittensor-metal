//! The errors of the `System` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::frame_system::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `System` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}
