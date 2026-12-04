//! The type `subtensor_runtime_common.proxy.CallInfo`.

use crate::fixed::{self, DecodeError};
use crate::registry::variants::subtensor_runtime_common_proxy_call_constraint_kind::{
    self, OptionKind,
};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `subtensor_runtime_common.proxy.CallInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Call<'input> {
    /// The `pallet_name` field of this event.
    pub pallet_name: Cursor<'input>,
    /// The `pallet_index` field of this event.
    pub pallet_index: u8,
    /// The `call_name` field of this event.
    pub call_name: Cursor<'input>,
    /// The `call_index` field of this event.
    pub call_index: u8,
    /// The `constraint` field of this event.
    pub constraint: OptionKind<'input>,
}

impl<'input> Call<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (pallet_name, rest) = Cursor::read_event(rest)?;
        let (pallet_index, rest) = fixed::scalar::<u8>(rest)?;
        let (call_name, rest) = Cursor::read_event(rest)?;
        let (call_index, rest) = fixed::scalar::<u8>(rest)?;
        let (constraint, rest) = subtensor_runtime_common_proxy_call_constraint_kind::read(rest)?;
        Ok((Self { pallet_name, pallet_index, call_name, call_index, constraint }, rest))
    }
}
