//! The type `pallet_contracts.primitives.StorageDeposit`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The SCALE variants of `pallet_contracts.primitives.StorageDeposit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageDeposit {
    /// The upstream `Refund` variant.
    Refund {
        /// The `value` field of this event.
        value: TaoBalance,
    },
    /// The upstream `Charge` variant.
    Charge {
        /// The `value` field of this event.
        value: TaoBalance,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(StorageDeposit, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = TaoBalance::decode(rest)?;
            Ok((StorageDeposit::Refund { value }, rest))
        }
        1 => {
            let (value, rest) = TaoBalance::decode(rest)?;
            Ok((StorageDeposit::Charge { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
