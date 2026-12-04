//! The type `pallet_contracts.primitives.ExecReturnValue`.

use crate::fixed::DecodeError;
use crate::registry::pallet_contracts_uapi::flags::return_flags::ReturnFlags;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_contracts.primitives.ExecReturnValue`.
#[derive(Debug, Clone, Copy)]
pub struct ExecReturn<'input> {
    /// The `flags` field of this event.
    pub flags: ReturnFlags,
    /// The `data` field of this event.
    pub data: Cursor<'input>,
}

impl<'input> ExecReturn<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (flags, rest) = ReturnFlags::decode(rest)?;
        let (data, rest) = Cursor::read_event(rest)?;
        Ok((Self { flags, data }, rest))
    }
}
