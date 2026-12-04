//! The type `evm_core.error.ExitError`.

use crate::fixed::{self, DecodeError};
use crate::registry::evm_core::opcode::Opcode;

/// The SCALE variants of `evm_core.error.ExitError`.
#[derive(Debug, Clone, Copy)]
pub enum ExitError<'input> {
    /// The upstream `CallTooDeep` variant.
    CallTooDeep,
    /// The upstream `CreateCollision` variant.
    CreateCollision,
    /// The upstream `CreateContractLimit` variant.
    CreateContractLimit,
    /// The upstream `CreateEmpty` variant.
    CreateEmpty,
    /// The upstream `DesignatedInvalid` variant.
    DesignatedInvalid,
    /// The upstream `InvalidCode` variant.
    InvalidCode {
        /// The `value` field of this event.
        value: Opcode,
    },
    /// The upstream `InvalidJump` variant.
    InvalidJump,
    /// The upstream `InvalidRange` variant.
    InvalidRange,
    /// The upstream `MaxNonce` variant.
    MaxNonce,
    /// The upstream `Other` variant.
    Message {
        /// The `value` field of this event.
        value: &'input str,
    },
    /// The upstream `OutOfFund` variant.
    OutOfFund,
    /// The upstream `OutOfGas` variant.
    OutOfGas,
    /// The upstream `OutOfOffset` variant.
    OutOfOffset,
    /// The upstream `PCUnderflow` variant.
    PcUnderflow,
    /// The upstream `StackOverflow` variant.
    StackOverflow,
    /// The upstream `StackUnderflow` variant.
    StackUnderflow,
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ExitError<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((ExitError::StackUnderflow, rest)),
        1 => Ok((ExitError::StackOverflow, rest)),
        2 => Ok((ExitError::InvalidJump, rest)),
        3 => Ok((ExitError::InvalidRange, rest)),
        4 => Ok((ExitError::DesignatedInvalid, rest)),
        5 => Ok((ExitError::CallTooDeep, rest)),
        6 => Ok((ExitError::CreateCollision, rest)),
        7 => Ok((ExitError::CreateContractLimit, rest)),
        15 => {
            let (value, rest) = Opcode::decode(rest)?;
            Ok((ExitError::InvalidCode { value }, rest))
        }
        8 => Ok((ExitError::OutOfOffset, rest)),
        9 => Ok((ExitError::OutOfGas, rest)),
        10 => Ok((ExitError::OutOfFund, rest)),
        11 => Ok((ExitError::PcUnderflow, rest)),
        12 => Ok((ExitError::CreateEmpty, rest)),
        13 => {
            let (value, rest) = fixed::text(rest)?;
            Ok((ExitError::Message { value }, rest))
        }
        14 => Ok((ExitError::MaxNonce, rest)),
        _ => Err(DecodeError::InvalidTag),
    }
}
