//! The type `Result`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_contracts::primitives::code_upload_return::CodeUploadReturn;
use crate::registry::sp_runtime::dispatch_error::{self, DispatchError};

/// The SCALE variants of `Result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    /// The upstream `Ok` variant.
    Ok {
        /// The `value` field of this event.
        value: CodeUploadReturn,
    },
    /// The upstream `Err` variant.
    Err {
        /// The `value` field of this event.
        value: DispatchError,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ResultKind, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = CodeUploadReturn::decode(rest)?;
            Ok((ResultKind::Ok { value }, rest))
        }
        1 => {
            let (value, rest) = dispatch_error::read(rest)?;
            Ok((ResultKind::Err { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
