//! The type `sp_runtime.transaction_validity.InvalidTransaction`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `sp_runtime.transaction_validity.InvalidTransaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidTransaction {
    /// The upstream `Call` variant.
    Call,
    /// The upstream `Payment` variant.
    Payment,
    /// The upstream `Future` variant.
    Future,
    /// The upstream `Stale` variant.
    Stale,
    /// The upstream `BadProof` variant.
    BadProof,
    /// The upstream `AncientBirthBlock` variant.
    AncientBirthBlock,
    /// The upstream `ExhaustsResources` variant.
    ExhaustsResources,
    /// The upstream `Custom` variant.
    Code {
        /// The `value` field of this event.
        value: u8,
    },
    /// The upstream `BadMandatory` variant.
    BadMandatory,
    /// The upstream `MandatoryValidation` variant.
    MandatoryValidation,
    /// The upstream `BadSigner` variant.
    BadSigner,
    /// The upstream `IndeterminateImplicit` variant.
    IndeterminateImplicit,
    /// The upstream `UnknownOrigin` variant.
    UnknownOrigin,
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(InvalidTransaction, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((InvalidTransaction::Call, rest)),
        1 => Ok((InvalidTransaction::Payment, rest)),
        2 => Ok((InvalidTransaction::Future, rest)),
        3 => Ok((InvalidTransaction::Stale, rest)),
        4 => Ok((InvalidTransaction::BadProof, rest)),
        5 => Ok((InvalidTransaction::AncientBirthBlock, rest)),
        6 => Ok((InvalidTransaction::ExhaustsResources, rest)),
        7 => {
            let (value, rest) = fixed::scalar::<u8>(rest)?;
            Ok((InvalidTransaction::Code { value }, rest))
        }
        8 => Ok((InvalidTransaction::BadMandatory, rest)),
        9 => Ok((InvalidTransaction::MandatoryValidation, rest)),
        10 => Ok((InvalidTransaction::BadSigner, rest)),
        11 => Ok((InvalidTransaction::IndeterminateImplicit, rest)),
        12 => Ok((InvalidTransaction::UnknownOrigin, rest)),
        _ => Err(DecodeError::InvalidTag),
    }
}
