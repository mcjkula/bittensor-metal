//! The type `Result`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_contracts::primitives::contract_access_error::ContractAccessError;
use crate::registry::variants::subtensor_module_alpha_v2_map_last_key::{self, OptionKind};

/// The SCALE variants of `Result`.
#[derive(Debug, Clone, Copy)]
pub enum ResultKind<'input> {
    /// The upstream `Ok` variant.
    Ok {
        /// The `value` field of this event.
        value: OptionKind<'input>,
    },
    /// The upstream `Err` variant.
    Err {
        /// The `value` field of this event.
        value: ContractAccessError,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ResultKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = subtensor_module_alpha_v2_map_last_key::read(rest)?;
            Ok((ResultKind::Ok { value }, rest))
        }
        1 => {
            let (value, rest) = ContractAccessError::read(rest)?;
            Ok((ResultKind::Err { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
