//! The type `pallet_preimage.OldRequestStatus`.

use crate::fixed::{self, DecodeError};
use crate::registry::tuples::account_id32_tao_balance::Tuple;
use crate::registry::variants::{
    pallet_preimage_old_request_status_requested_deposit,
    pallet_subtensor_pallet_event_view_subnet_lease_created_end_block,
};

/// The SCALE variants of `pallet_preimage.OldRequestStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OldRequestStatus {
    /// The upstream `Unrequested` variant.
    Unrequested {
        /// The `deposit` field of this event.
        deposit: Tuple,
        /// The `len` field of this event.
        len: u32,
    },
    /// The upstream `Requested` variant.
    Requested {
        /// The `deposit` field of this event.
        deposit: pallet_preimage_old_request_status_requested_deposit::OptionKind,
        /// The `count` field of this event.
        count: u32,
        /// The `len` field of this event.
        len: pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKind,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OldRequestStatus, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (deposit, rest) = Tuple::read(rest)?;
            let (len, rest) = fixed::scalar::<u32>(rest)?;
            Ok((OldRequestStatus::Unrequested { deposit, len }, rest))
        }
        1 => {
            let (deposit, rest) = pallet_preimage_old_request_status_requested_deposit::read(rest)?;
            let (count, rest) = fixed::scalar::<u32>(rest)?;
            let (len, rest) =
                pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::read(rest)?;
            Ok((OldRequestStatus::Requested { deposit, count, len }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
