//! The events of the `BaseFee` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::u256;
use crate::registry::sp_arithmetic::per_things::permill::Permill;

/// The events of the `BaseFee` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `NewBaseFeePerGas` variant.
    NewBaseFeePerGas {
        /// The `fee` field of this event.
        fee: u256::U256,
    },
    /// The upstream `BaseFeeOverflow` variant.
    BaseFeeOverflow,
    /// The upstream `NewElasticity` variant.
    NewElasticity {
        /// The `elasticity` field of this event.
        elasticity: Permill,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (fee, rest) = u256::U256::decode(rest)?;
            Ok((Event::NewBaseFeePerGas { fee }, rest))
        }
        1 => Ok((Event::BaseFeeOverflow, rest)),
        2 => {
            let (elasticity, rest) = Permill::decode(rest)?;
            Ok((Event::NewElasticity { elasticity }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
