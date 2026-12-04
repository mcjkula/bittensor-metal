//! The events of the `Ethereum` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::evm_core::error::exit_reason::{self, ExitReason};
use crate::registry::primitive_types::{h160, h256};
use crate::sequence::system_extrinsic_data::Cursor;

/// The events of the `Ethereum` pallet.
#[derive(Debug, Clone, Copy)]
pub enum Event<'input> {
    /// The upstream `Executed` variant.
    Executed {
        /// The `from` field of this event.
        from: h160::H160,
        /// The `to` field of this event.
        to: h160::H160,
        /// The `transaction_hash` field of this event.
        transaction_hash: h256::H256,
        /// The `exit_reason` field of this event.
        exit_reason: ExitReason<'input>,
        /// The `extra_data` field of this event.
        extra_data: Cursor<'input>,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event<'_>, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (from, rest) = h160::H160::decode(rest)?;
            let (to, rest) = h160::H160::decode(rest)?;
            let (transaction_hash, rest) = h256::H256::decode(rest)?;
            let (exit_reason, rest) = exit_reason::read(rest)?;
            let (extra_data, rest) = Cursor::read_event(rest)?;
            Ok((Event::Executed { from, to, transaction_hash, exit_reason, extra_data }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
