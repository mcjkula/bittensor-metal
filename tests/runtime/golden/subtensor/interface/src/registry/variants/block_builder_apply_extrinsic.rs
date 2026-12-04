//! The type `Result`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_runtime::transaction_validity::transaction_validity_error::{
    self, TransactionValidityError,
};
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid;

/// The SCALE variants of `Result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    /// The upstream `Ok` variant.
    Ok {
        /// The `value` field of this event.
        value: pallet_subtensor_pallet_event_view_sudid::ResultKind,
    },
    /// The upstream `Err` variant.
    Err {
        /// The `value` field of this event.
        value: TransactionValidityError,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ResultKind, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
            Ok((ResultKind::Ok { value }, rest))
        }
        1 => {
            let (value, rest) = transaction_validity_error::read(rest)?;
            Ok((ResultKind::Err { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
