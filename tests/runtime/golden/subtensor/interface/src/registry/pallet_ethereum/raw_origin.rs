//! The type `pallet_ethereum.RawOrigin`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h160;

/// The SCALE variants of `pallet_ethereum.RawOrigin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawOrigin {
    /// The upstream `EthereumTransaction` variant.
    EthereumTransaction {
        /// The `value` field of this event.
        value: h160::H160,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(RawOrigin, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = h160::H160::decode(rest)?;
            Ok((RawOrigin::EthereumTransaction { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
