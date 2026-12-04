//! The errors of the `Sudo` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_sudo::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Sudo` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}
