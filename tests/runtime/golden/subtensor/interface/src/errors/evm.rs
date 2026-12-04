//! The errors of the `EVM` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_evm::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `EVM` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}
