//! The errors of the `Multisig` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_multisig::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Multisig` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}
