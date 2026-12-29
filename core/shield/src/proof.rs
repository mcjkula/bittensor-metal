//! The metadata proof of a Shield transaction: the inner transaction's proof, which also covers
//! the outer `MevShield::submit_encrypted` call and the outer extension values.

use core::error::Error;
use core::fmt;

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::CallInput;
use bittensor_metadata::schema::SchemaError;
use bittensor_runtime::encoding::{self, EncodingError};

use crate::transaction;

/// Why a Shield transaction's outer call is not found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallInputError {
    /// The call's encoding is unreadable.
    MalformedCall(QueryError),
    /// The extrinsic metadata is unreadable.
    MalformedExtrinsic(QueryError),
    /// The call type has no `MevShield::submit_encrypted` of Subtensor's shape.
    MetadataMismatch(SchemaError),
    /// The address or signature type gives no tags.
    UnsupportedEncoding(EncodingError),
}

impl From<SchemaError> for CallInputError {
    // laws: unverified -- wraps foreign bittensor_metadata schema error type
    fn from(source: SchemaError) -> Self {
        Self::MetadataMismatch(source)
    }
}

impl From<EncodingError> for CallInputError {
    // laws: unverified -- wraps foreign bittensor_runtime encoding error type
    fn from(source: EncodingError) -> Self {
        Self::UnsupportedEncoding(source)
    }
}

impl fmt::Display for CallInputError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::MalformedCall(_) => "shield outer call encoding is unreadable",
            Self::MalformedExtrinsic(_) => "shield extrinsic metadata is unreadable",
            Self::MetadataMismatch(_) => {
                "metadata lacks Subtensor's MevShield::submit_encrypted call"
            }
            Self::UnsupportedEncoding(_) => "metadata address or signature encoding is unsupported",
        })
    }
}

impl Error for CallInputError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MalformedCall(source) | Self::MalformedExtrinsic(source) => Some(source),
            Self::MetadataMismatch(source) => Some(source),
            Self::UnsupportedEncoding(source) => Some(source),
        }
    }
}

/// Returns the outer call of a Shield transaction with the outer extension and implicit values.
///
/// The metadata must sign with Substrate's address and signature types; the result is the
/// second call of a proof generator.
// laws: unverified -- queries foreign bittensor_metadata and bittensor_runtime encoding types
pub fn call_input<'bytes>(
    metadata: &Metadata<'bytes>,
    outer_extension: &'bytes [u8],
    outer_implicit: &'bytes [u8],
) -> Result<CallInput<'bytes>, CallInputError> {
    let types = metadata.extrinsic().map_err(CallInputError::MalformedExtrinsic)?.header;
    let _: encoding::SignedEncoding =
        encoding::signed(metadata, types.address_ty, types.signature_ty)?;
    let submit = transaction::submit_call(metadata, types.call_ty)?;
    let call = metadata.call_encoding_at(&submit).map_err(CallInputError::MalformedCall)?;
    Ok(CallInput { call, extension: outer_extension, implicit: outer_implicit })
}
