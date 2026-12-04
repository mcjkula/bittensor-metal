//! The type `node_subtensor_runtime.RuntimeHoldReason`.

use crate::fixed::{self, DecodeError};
use crate::registry::{pallet_contracts, pallet_preimage, pallet_safe_mode};

/// The SCALE variants of `node_subtensor_runtime.RuntimeHoldReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeHoldReason {
    /// The upstream `Preimage` variant.
    Preimage {
        /// The `value` field of this event.
        value: pallet_preimage::pallet::hold_reason::HoldReason,
    },
    /// The upstream `SafeMode` variant.
    SafeMode {
        /// The `value` field of this event.
        value: pallet_safe_mode::pallet::hold_reason::HoldReason,
    },
    /// The upstream `Contracts` variant.
    Contracts {
        /// The `value` field of this event.
        value: pallet_contracts::pallet::hold_reason::HoldReason,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(RuntimeHoldReason, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        14 => {
            let (value, rest) = pallet_preimage::pallet::hold_reason::HoldReason::read(rest)?;
            Ok((RuntimeHoldReason::Preimage { value }, rest))
        }
        20 => {
            let (value, rest) = pallet_safe_mode::pallet::hold_reason::HoldReason::read(rest)?;
            Ok((RuntimeHoldReason::SafeMode { value }, rest))
        }
        29 => {
            let (value, rest) = pallet_contracts::pallet::hold_reason::HoldReason::read(rest)?;
            Ok((RuntimeHoldReason::Contracts { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
