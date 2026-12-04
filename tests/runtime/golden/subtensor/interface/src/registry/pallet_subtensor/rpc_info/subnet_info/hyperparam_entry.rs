//! The type `pallet_subtensor.rpc_info.subnet_info.HyperparamEntry`.

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::rpc_info::subnet_info::hyperparam::{self, Hyperparam};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_subtensor.rpc_info.subnet_info.HyperparamEntry`.
#[derive(Debug, Clone, Copy)]
pub struct HyperparamEntry<'input> {
    /// The `name` field of this event.
    pub name: Cursor<'input>,
    /// The `value` field of this event.
    pub value: Hyperparam,
}

impl<'input> HyperparamEntry<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (name, rest) = Cursor::read_event(rest)?;
        let (value, rest) = hyperparam::read(rest)?;
        Ok((Self { name, value }, rest))
    }
}
