//! The type `subtensor_runtime_common.proxy.CallConstraint`.

use crate::fixed::{self, DecodeError};
use crate::sequence::system_extrinsic_data::Cursor;

/// The SCALE variants of `subtensor_runtime_common.proxy.CallConstraint`.
#[derive(Debug, Clone, Copy)]
pub enum CallConstraint<'input> {
    /// The upstream `ParamLessThan` variant.
    ParamLessThan {
        /// The `param_name` field of this event.
        param_name: Cursor<'input>,
        /// The `limit` field of this event.
        limit: [u8; 16],
    },
    /// The upstream `NestedCallMustBe` variant.
    NestedCallMustBe {
        /// The `param_name` field of this event.
        param_name: Cursor<'input>,
        /// The `pallet_name` field of this event.
        pallet_name: Cursor<'input>,
        /// The `call_name` field of this event.
        call_name: Cursor<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(CallConstraint<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (param_name, rest) = Cursor::read_event(rest)?;
            let (limit, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
            Ok((CallConstraint::ParamLessThan { param_name, limit }, rest))
        }
        1 => {
            let (param_name, rest) = Cursor::read_event(rest)?;
            let (pallet_name, rest) = Cursor::read_event(rest)?;
            let (call_name, rest) = Cursor::read_event(rest)?;
            Ok((CallConstraint::NestedCallMustBe { param_name, pallet_name, call_name }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
