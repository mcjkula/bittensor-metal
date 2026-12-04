//! The type `node_subtensor_runtime.OriginCaller`.

use crate::fixed::{self, DecodeError};
use crate::registry::frame_support::dispatch;
use crate::registry::pallet_ethereum;

/// The SCALE variants of `node_subtensor_runtime.OriginCaller`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginCaller {
    /// The upstream `system` variant.
    SystemOrigin {
        /// The `value` field of this event.
        value: dispatch::raw_origin::RawOrigin,
    },
    /// The upstream `Ethereum` variant.
    Ethereum {
        /// The `value` field of this event.
        value: pallet_ethereum::raw_origin::RawOrigin,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OriginCaller, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = dispatch::raw_origin::read(rest)?;
            Ok((OriginCaller::SystemOrigin { value }, rest))
        }
        21 => {
            let (value, rest) = pallet_ethereum::raw_origin::read(rest)?;
            Ok((OriginCaller::Ethereum { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
