//! The extrinsic exports: the era, the extrinsic cursor, the signing payload, message and
//! extrinsic writers, and signing.
//!
//! Each export admits its arguments in deterministic precedence order, and writes nothing until it
//! succeeds, except for the required lengths reported on `OutputTooSmall`.

use core::ptr::NonNull;

use bittensor_crypto::ss58;
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::schema::SchemaError;
use bittensor_metadata::value::WalkError;
use bittensor_runtime::encoding::{TagError, VariantError};
use bittensor_runtime::message::{Payload, SignedExtensionsError};
use bittensor_runtime::sign::{self, VerifyError};
use bittensor_runtime::signed::MultiSignature;

use crate::admission;
use crate::crypto::ecdsa::EcdsaSignature;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::sr25519::Sr25519Signature;
use crate::range::Extent;
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

pub mod construction;
pub mod extrinsics_root;
pub mod grandpa;
pub mod header;
pub mod mortality;
pub mod signers;
pub mod walk;

/// `BT_BOOL_TRUE`.
pub(crate) const TRUE: u8 = 1;

/// `BT_BOOL_FALSE`.
pub(crate) const FALSE: u8 = 0;

/// A header signature of one scheme, which an extrinsic carries as a `MultiSignature`.
///
/// Each export names its scheme by its signature type, so an export of one scheme links only
/// that scheme's verifier.
pub(crate) trait SchemeSignature {
    /// The signature as the `MultiSignature` variant of its scheme.
    fn multi(&self) -> MultiSignature<'_>;

    /// Whether the signature signs `message` for `account`.
    ///
    /// # Errors
    ///
    /// The errors of the scheme's verification in [`sign`].
    fn verify(
        &self,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError>;

    /// Verifies `signature` when it carries this scheme's variant, linking only this scheme's
    /// verifier.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::verify`].
    fn verify_multi(
        signature: MultiSignature<'_>,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError>
    where
        Self: Sized;
}

impl SchemeSignature for Ed25519Signature {
    fn multi(&self) -> MultiSignature<'_> {
        MultiSignature::Ed25519(&self.bytes)
    }

    fn verify(
        &self,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError> {
        sign::verify_ed25519(account, &self.bytes, message)
    }

    fn verify_multi(
        signature: MultiSignature<'_>,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError> {
        match signature {
            MultiSignature::Ed25519(bytes) => sign::verify_ed25519(account, bytes, message),
            MultiSignature::Sr25519(_) | MultiSignature::Ecdsa(_) => Ok(false),
        }
    }
}

impl SchemeSignature for Sr25519Signature {
    fn multi(&self) -> MultiSignature<'_> {
        MultiSignature::Sr25519(&self.bytes)
    }

    fn verify(
        &self,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError> {
        sign::verify_sr25519(account, &self.bytes, message)
    }

    fn verify_multi(
        signature: MultiSignature<'_>,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError> {
        match signature {
            MultiSignature::Sr25519(bytes) => sign::verify_sr25519(account, bytes, message),
            MultiSignature::Ed25519(_) | MultiSignature::Ecdsa(_) => Ok(false),
        }
    }
}

impl SchemeSignature for EcdsaSignature {
    fn multi(&self) -> MultiSignature<'_> {
        MultiSignature::Ecdsa(&self.bytes)
    }

    fn verify(
        &self,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError> {
        sign::verify_ecdsa(account, &self.bytes, message)
    }

    fn verify_multi(
        signature: MultiSignature<'_>,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        message: &[u8],
    ) -> Result<bool, VerifyError> {
        match signature {
            MultiSignature::Ecdsa(bytes) => sign::verify_ecdsa(account, bytes, message),
            MultiSignature::Ed25519(_) | MultiSignature::Sr25519(_) => Ok(false),
        }
    }
}

/// The slices of a transaction a caller lends: the call and the two value encodings.
const LENT_SLICES: usize = 3;

/// The call and values of a transaction a caller lends (`BtRuntimeTransaction`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RuntimeTransaction {
    /// The call.
    pub call: Slice,
    /// The explicit extension values.
    pub extension: Slice,
    /// The implicit extension values.
    pub implicit: Slice,
}

const _: () = assert!(
    size_of::<RuntimeTransaction>() == 3 * size_of::<Slice>()
        && align_of::<RuntimeTransaction>() == align_of::<usize>(),
    "BtRuntimeTransaction layout",
);

impl RuntimeTransaction {
    /// The extents, in the header's argument order.
    pub(crate) fn extents(&self) -> [Extent; LENT_SLICES] {
        [self.call.extent(), self.extension.extent(), self.implicit.extent()]
    }

    /// Checks each input slice in order: the extension and implicit values, then the call.
    pub(crate) fn checked(&self) -> Result<&Self, Status> {
        let _: Option<_> = self.extension.extent().range().map_err(Status::extent)?;
        let _: Option<_> = self.implicit.extent().range().map_err(Status::extent)?;
        let _: Option<_> = self.call.extent().range().map_err(Status::extent)?;
        Ok(self)
    }

    /// The payload the slices lend.
    ///
    /// # Safety
    ///
    /// Each slice lends readable bytes that nothing writes for the call.
    pub(crate) unsafe fn payload<'call>(&self) -> Result<Payload<'call>, Status> {
        // SAFETY: the caller guarantees the values are readable.
        let extension = unsafe { admission::input(self.extension) }?;
        // SAFETY: as above.
        let implicit = unsafe { admission::input(self.implicit) }?;
        // SAFETY: as above.
        let call = unsafe { admission::input(self.call) }?;
        Ok(Payload { call, extension, implicit })
    }
}

/// An output and the out-parameter of its written length.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Written {
    /// The output.
    pub output: MutSlice,
    /// The written length.
    pub written: Option<NonNull<usize>>,
}

impl Written {
    /// The extents, in the header's argument order.
    pub(crate) fn extents(&self) -> [Extent; 2] {
        [self.output.extent(), Extent::pointee(self.written)]
    }

    /// Checks the output buffer extent, then admits the written-length pointer.
    pub(crate) fn checked(&self) -> Result<NonNull<usize>, Status> {
        let _: Option<_> = self.output.extent().range().map_err(Status::extent)?;
        admission::admitted(self.written)
    }
}

/// The slice that lends `bytes`, which a part or carrier returns to the caller.
pub(crate) const fn lent_bytes(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// Writes the length of a write that succeeded, or that an output too small needs.
///
/// # Safety
///
/// `written` is admitted and separated from every buffer of the call.
pub(crate) const unsafe fn publish_length(
    written: NonNull<usize>,
    length: Result<usize, (Status, usize)>,
) -> Result<(), Status> {
    match length {
        Ok(length) => {
            // SAFETY: the caller guarantees the write.
            unsafe { admission::put(written, length) };
            Ok(())
        }
        Err((Status::OutputTooSmall, required)) => {
            // SAFETY: as above.
            unsafe { admission::put(written, required) };
            Err(Status::OutputTooSmall)
        }
        Err((failure, _)) => Err(failure),
    }
}

/// The status of a value that does not fit its type.
pub(crate) const fn walk_status(failure: WalkError) -> Status {
    match failure {
        WalkError::UnknownType => Status::RuntimeUnknownType,
        WalkError::NestingTooDeep => Status::RuntimeNestingTooDeep,
        WalkError::Malformed | WalkError::InvalidField => Status::RuntimeEncodeMismatch,
    }
}

/// The status of an unreadable type.
pub(crate) const fn query_status(failure: QueryError) -> Status {
    match failure {
        QueryError::UnknownType => Status::RuntimeUnknownType,
        QueryError::Malformed => Status::RuntimeEncodeMismatch,
    }
}

/// The status of values that do not fit the metadata.
pub(crate) const fn signed_extensions_status(failure: SignedExtensionsError) -> Status {
    match failure {
        SignedExtensionsError::InvalidHeader(query) => query_status(query),
        SignedExtensionsError::UnsupportedExtrinsicVersion => {
            Status::RuntimeUnsupportedExtrinsicVersion
        }
        SignedExtensionsError::InvalidValue(walk) => walk_status(walk),
        SignedExtensionsError::InvalidExtension(ViewError::Malformed)
        | SignedExtensionsError::SpecVersionMismatch
        | SignedExtensionsError::TransactionVersionMismatch
        | SignedExtensionsError::UnexpectedTrailingBytes => Status::RuntimeEncodeMismatch,
    }
}

/// The status of a missing signing tag.
pub(crate) const fn tag_status(failure: TagError) -> Status {
    match failure {
        TagError::InvalidHeader(query)
        | TagError::InvalidVariant(VariantError::InvalidType(query)) => query_status(query),
        TagError::InvalidVariant(VariantError::InvalidField(SchemaError::UnknownType)) => {
            Status::RuntimeUnknownType
        }
        TagError::InvalidVariant(VariantError::NestingTooDeep) => Status::RuntimeNestingTooDeep,
        TagError::InvalidVariant(
            VariantError::MetadataMismatch
            | VariantError::MissingVariant
            | VariantError::InvalidField(SchemaError::MetadataMismatch),
        ) => Status::RuntimeMetadataMismatch,
        TagError::InvalidVariant(
            VariantError::InvalidVariant(ViewError::Malformed)
            | VariantError::InvalidField(SchemaError::Malformed),
        ) => Status::RuntimeEncodeMismatch,
    }
}

#[cfg(test)]
mod tests;
