//! The type `pallet_preimage.RequestStatus`.

use crate::fixed::{self, DecodeError};
use crate::registry::tuples::account_id32_hold_consideration::Tuple;
use crate::registry::variants::{
    pallet_preimage_request_status_requested_maybe_ticket,
    pallet_subtensor_pallet_event_view_subnet_lease_created_end_block,
};

/// The SCALE variants of `pallet_preimage.RequestStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestStatus {
    /// The upstream `Unrequested` variant.
    Unrequested {
        /// The `ticket` field of this event.
        ticket: Tuple,
        /// The `len` field of this event.
        len: u32,
    },
    /// The upstream `Requested` variant.
    Requested {
        /// The `maybe_ticket` field of this event.
        maybe_ticket: pallet_preimage_request_status_requested_maybe_ticket::OptionKind,
        /// The `count` field of this event.
        count: u32,
        /// The `maybe_len` field of this event.
        maybe_len: pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKind,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(RequestStatus, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (ticket, rest) = Tuple::read(rest)?;
            let (len, rest) = fixed::scalar::<u32>(rest)?;
            Ok((RequestStatus::Unrequested { ticket, len }, rest))
        }
        1 => {
            let (maybe_ticket, rest) =
                pallet_preimage_request_status_requested_maybe_ticket::read(rest)?;
            let (count, rest) = fixed::scalar::<u32>(rest)?;
            let (maybe_len, rest) =
                pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::read(rest)?;
            Ok((RequestStatus::Requested { maybe_ticket, count, maybe_len }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
