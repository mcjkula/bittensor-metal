//! The metadata proof of a Shield transaction: the inner transaction's proof, which also covers
//! the outer `MevShield::submit_encrypted` call and the outer extension values.

use metadata::decode::QueryError;
use metadata::decode::open::Metadata;
use metadata::proof::generate::CallInput;
use metadata::schema::SchemaError;
use runtime::extrinsic::encoding::{self, EncodingError};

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

/// Returns the outer call of a Shield transaction with the outer extension and implicit values.
///
/// The metadata must sign with Substrate's address and signature types; the result is the
/// second call of a proof generator.
pub fn call_input<'bytes>(
    metadata: &Metadata<'bytes>,
    outer_extension: &'bytes [u8],
    outer_implicit: &'bytes [u8],
) -> Result<CallInput<'bytes>, CallInputError> {
    let types = metadata.extrinsic().map_err(CallInputError::MalformedExtrinsic)?.header;
    let _: encoding::SignedEncoding =
        encoding::signed(metadata, types.address_ty, types.signature_ty)
            .map_err(CallInputError::UnsupportedEncoding)?;
    let submit = transaction::submit_call(metadata, types.call_ty)
        .map_err(CallInputError::MetadataMismatch)?;
    let call = metadata.call_encoding_at(&submit).map_err(CallInputError::MalformedCall)?;
    Ok(CallInput { call, extension: outer_extension, implicit: outer_implicit })
}
