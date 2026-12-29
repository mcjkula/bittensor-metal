//! A cursor over the parts of an encoded extrinsic: for a signed one its address, signature and
//! each extension value, then its call.
//!
//! The cursor is integers only, so that a caller may keep it in its own memory; the encoded
//! bytes and the metadata or proof transaction that types them are passed to every step.

use core::error::Error;
use core::fmt;

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::decode::open::{Metadata, MetadataView};
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::verified::Verified;
use bittensor_metadata::proof::{ProofError, parts};
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::value::{Resolver, WalkError, walk};
use bittensor_scale::sequence;

use crate::message;

pub mod static_decoder;

/// The bits of the version byte that hold the version.
const VERSION_MASK: u8 = 0x3F;

/// The bits of the version byte that hold the extrinsic's kind.
const KIND_MASK: u8 = 0xC0;

/// The kind bits of a bare extrinsic.
const BARE: u8 = 0x00;

/// The kind bits of a general extrinsic.
const GENERAL: u8 = 0x40;

/// The kind bits of a signed extrinsic.
const SIGNED: u8 = 0x80;

/// Extrinsic version 5, used by bare and general extrinsics.
const VERSION_5: u8 = 5;

/// The sole supported transaction extension version of a general version 5 extrinsic.
const GENERAL_EXTENSION_VERSION: u8 = 0;

/// The fewest bytes of an extrinsic: its length prefix and version byte.
pub const MIN_EXTRINSIC_BYTES: usize = 2;

/// The stage that reads the address.
const STAGE_ADDRESS: u32 = 0;

/// The stage that reads the signature.
const STAGE_SIGNATURE: u32 = 1;

/// The stage that reads the extension values.
const STAGE_EXTENSION: u32 = 2;

/// The stage that reads the call.
const STAGE_CALL: u32 = 3;

/// The stage after the call.
const STAGE_DONE: u32 = 4;

/// What a part of an extrinsic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PartKind<'bytes> {
    /// The signer's address.
    Address,
    /// The signature.
    Signature,
    /// The explicit value of the transaction extension with this identifier.
    Extension(&'bytes [u8]),
    /// The call.
    Call,
}

/// One part of an extrinsic: its kind, type and bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Part<'bytes> {
    /// What the part is.
    pub kind: PartKind<'bytes>,
    /// Its type.
    pub type_id: TypeId,
    /// Its encoding.
    pub encoded: &'bytes [u8],
}

/// Reasons a cursor does not step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorError {
    /// The cursor holds a state no step reaches.
    InvalidCursor,
    /// A transaction extension of the metadata is unreadable.
    InvalidExtension(ViewError),
    /// The extrinsic metadata is unreadable.
    InvalidHeader(QueryError),
    /// An extension of the proof transaction is unreadable.
    InvalidProofExtension(ProofError),
    /// A part is not a value of its type.
    InvalidValue(WalkError),
    /// The extrinsic's length prefix, version byte or part lengths do not hold.
    MalformedExtrinsic,
    /// The version byte names no extrinsic the metadata or proof accepts.
    UnsupportedExtrinsicVersion,
}

impl From<ViewError> for CursorError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: ViewError) -> Self {
        Self::InvalidExtension(source)
    }
}

impl From<QueryError> for CursorError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: QueryError) -> Self {
        Self::InvalidHeader(source)
    }
}

impl From<ProofError> for CursorError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: ProofError) -> Self {
        Self::InvalidProofExtension(source)
    }
}

impl From<WalkError> for CursorError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: WalkError) -> Self {
        Self::InvalidValue(source)
    }
}

impl fmt::Display for CursorError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidCursor => "extrinsic cursor is in an unreachable state",
            Self::InvalidExtension(_) => "metadata transaction extension is unreadable",
            Self::InvalidHeader(_) => "extrinsic metadata header is unreadable",
            Self::InvalidProofExtension(_) => "proof transaction extension is unreadable",
            Self::InvalidValue(_) => "extrinsic part does not match its type",
            Self::MalformedExtrinsic => {
                "extrinsic length prefix, version byte, or part boundaries are malformed"
            }
            Self::UnsupportedExtrinsicVersion => {
                "extrinsic version is not supported by the metadata or proof"
            }
        })
    }
}

impl Error for CursorError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidExtension(source) => Some(source),
            Self::InvalidHeader(source) => Some(source),
            Self::InvalidProofExtension(source) => Some(source),
            Self::InvalidValue(source) => Some(source),
            Self::InvalidCursor | Self::MalformedExtrinsic | Self::UnsupportedExtrinsicVersion => {
                None
            }
        }
    }
}

/// A part's type and bytes, as a decoder reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Decoded<'input> {
    /// The part's type.
    type_id: TypeId,
    /// Its encoding.
    encoded: &'input [u8],
}

/// An extension value, as a decoder reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ExtensionDecoded<'bytes, 'input> {
    /// The extension's identifier.
    identifier: &'bytes [u8],
    /// The value's type.
    type_id: TypeId,
    /// Its encoding.
    encoded: &'input [u8],
}

/// Compact verified proof transaction buffers for stepping an extrinsic cursor without reopening
/// [`Transaction`] or [`VerifiedView`](bittensor_metadata::proof::verify::VerifiedView).
#[derive(Debug, Clone, Copy)]
pub struct ProofParts<'bytes, 'verified> {
    /// The proof bytes.
    pub proof: &'bytes [u8],
    /// The call bytes.
    pub call: &'bytes [u8],
    /// The explicit extension bytes.
    pub extension: &'bytes [u8],
    /// The implicit extension bytes.
    pub implicit: &'bytes [u8],
    /// The verified workspace bytes after the handle and owner byte.
    pub workspace: &'bytes [u8],
    /// The verified proof facts.
    pub verified: &'verified Verified,
}

/// Compact [`Decode`] wrapper over a borrowed [`MetadataView`].
#[derive(Clone, Copy)]
struct ViewDecode<'view, 'bytes, 'opened>(&'view MetadataView<'bytes, 'opened>);

impl<'bytes> Decode<'bytes> for ViewDecode<'_, 'bytes, '_> {
    // laws: unverified -- reads extrinsic parts through foreign MetadataView handle
    fn extension_count(self) -> Result<usize, CursorError> {
        let count = self.0.extension_count().ok_or(CursorError::UnsupportedExtrinsicVersion)?;
        let Ok(count) = usize::try_from(count) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        Ok(count)
    }

    // laws: unverified -- reads extrinsic parts through foreign MetadataView handle
    fn supports_version(self, version: u8) -> Result<bool, CursorError> {
        let header = self.0.extrinsic_header()?;
        Ok(message::supports_version(header.supported_versions, version))
    }

    // laws: unverified -- reads extrinsic parts through foreign MetadataView handle
    fn signer_part(self, kind: SignerPart, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        let type_id = signer_type_id(self.0, kind)?;
        decode_value(self.0, type_id, encoded)
    }

    // laws: unverified -- reads extrinsic parts through foreign MetadataView handle
    fn extension<'input>(
        self,
        index: u32,
        encoded: &'input [u8],
    ) -> Result<ExtensionDecoded<'bytes, 'input>, CursorError> {
        let (identifier, ty) = extension_info(self.0, index)?;
        let decoded = decode_value(self.0, ty, encoded)?;
        Ok(ExtensionDecoded { identifier, type_id: ty, encoded: decoded.encoded })
    }

    // laws: unverified -- reads extrinsic parts through foreign MetadataView handle
    fn call(self, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        decode_value(self.0, self.0.call_ty(), encoded)
    }
}

/// Reads the address or signature type id from `view` out of line so the extrinsic header does not
/// remain live on the stack across `decode_value`.
// reason: keeps 20-byte `ExtrinsicHeader` out of `next_metadata_view`'s stack frame on
// Cortex-M33 (PR2).
#[inline(never)]
fn signer_type_id(view: &MetadataView<'_, '_>, kind: SignerPart) -> Result<TypeId, CursorError> {
    let header = view.extrinsic_header()?;
    Ok(match kind {
        SignerPart::Address => header.address_ty,
        SignerPart::Signature => header.signature_ty,
    })
}

/// Reads the identifier and explicit type id of extension `index` from `view` out of line.
// reason: keeps 16-byte `TransactionExtension` out of `next_metadata_view`'s stack frame on
// Cortex-M33 (PR2).
#[inline(never)]
fn extension_info<'bytes>(
    view: &MetadataView<'bytes, '_>,
    index: u32,
) -> Result<(&'bytes [u8], TypeId), CursorError> {
    if view.extension_count().is_none() {
        return Err(CursorError::UnsupportedExtrinsicVersion);
    }
    let item = view
        .extension_at(index)
        .map_err(|_err| CursorError::InvalidExtension(ViewError::Malformed))?
        .ok_or(CursorError::MalformedExtrinsic)?;
    Ok((item.identifier, item.ty))
}

impl<'bytes> Decode<'bytes> for &ProofParts<'bytes, '_> {
    // laws: unverified -- reads extrinsic parts through foreign Verified proof handle
    fn extension_count(self) -> Result<usize, CursorError> {
        let Ok(count) = usize::try_from(self.verified.extension_count()) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        Ok(count)
    }

    // laws: unverified -- reads extrinsic parts through foreign Verified proof handle
    fn supports_version(self, version: u8) -> Result<bool, CursorError> {
        Ok(version == self.verified.extrinsic_version())
    }

    // laws: unverified -- reads extrinsic parts through foreign Verified proof handle
    fn signer_part(self, kind: SignerPart, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        proof_signer_part(self, kind, encoded)
    }

    // laws: unverified -- reads extrinsic parts through foreign Verified proof handle
    fn extension<'input>(
        self,
        index: u32,
        encoded: &'input [u8],
    ) -> Result<ExtensionDecoded<'bytes, 'input>, CursorError> {
        let Ok(position) = usize::try_from(index) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        let item = parts::extension_at(
            self.proof,
            self.extension,
            self.implicit,
            self.workspace,
            self.verified,
            position,
        )?;
        let value = encoded
            .get(..item.explicit.len())
            .filter(|value| *value == item.explicit)
            .ok_or(CursorError::MalformedExtrinsic)?;
        Ok(ExtensionDecoded {
            identifier: item.identifier,
            type_id: item.explicit_type_id,
            encoded: value,
        })
    }

    // laws: unverified -- reads extrinsic parts through foreign Verified proof handle
    fn call(self, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        if encoded != self.call {
            return Err(CursorError::MalformedExtrinsic);
        }
        Ok(Decoded { type_id: self.verified.call_ty(), encoded })
    }
}

/// Decodes a proof transaction's address or signature part out of line so `LeafView` stays off
/// `ExtrinsicCursor::advance`'s frame during extension steps.
// reason: keeps 20-byte `LeafView` out of `ExtrinsicCursor::advance::<&ProofParts>` on
// Cortex-M33 (PR2).
#[inline(never)]
fn proof_signer_part<'input>(
    parts: &ProofParts<'_, '_>,
    kind: SignerPart,
    encoded: &'input [u8],
) -> Result<Decoded<'input>, CursorError> {
    let leaf = parts::leaf_view(parts.proof, parts.workspace, parts.verified)?;
    let type_id = match kind {
        SignerPart::Address => parts.verified.address_ty(),
        SignerPart::Signature => parts.verified.signature_ty(),
    };
    decode_value(&leaf, type_id, encoded)
}

/// What types the parts of an extrinsic: a metadata, or a verified proof transaction whose own
/// extension values and call the parts must be.
#[derive(Debug, Clone, Copy)]
pub enum Decoder<'owner, 'bytes> {
    /// A metadata.
    Metadata(&'owner Metadata<'bytes>),
    /// A proof transaction.
    ProofTransaction(&'owner Transaction<'bytes>),
}

/// The version facts and prefix readers an extrinsic cursor uses.
trait Decode<'bytes>: Copy {
    /// Returns the number of signed extensions or the error reading that count.
    fn extension_count(self) -> Result<usize, CursorError>;

    /// Returns whether extrinsics of `version` are accepted, or the error reading the versions.
    fn supports_version(self, version: u8) -> Result<bool, CursorError>;

    /// Reads the address or signature at the front of `encoded`, or returns its decoding error.
    fn signer_part(self, kind: SignerPart, encoded: &[u8]) -> Result<Decoded<'_>, CursorError>;

    /// Reads extension `index` at the front of `encoded`, or returns its decoding error.
    fn extension<'input>(
        self,
        index: u32,
        encoded: &'input [u8],
    ) -> Result<ExtensionDecoded<'bytes, 'input>, CursorError>;

    /// Reads the call at the front of `encoded`, or returns its decoding error.
    fn call(self, encoded: &[u8]) -> Result<Decoded<'_>, CursorError>;
}

impl<'bytes> Decode<'bytes> for Decoder<'_, 'bytes> {
    // laws: unverified -- reads extrinsic parts through foreign Metadata or Transaction handle
    /// Returns the number of transaction extensions of a signed extrinsic.
    fn extension_count(self) -> Result<usize, CursorError> {
        match self {
            Self::Metadata(metadata) => {
                let count =
                    metadata.extension_count().ok_or(CursorError::UnsupportedExtrinsicVersion)?;
                let Ok(count) = usize::try_from(count) else {
                    return Err(CursorError::MalformedExtrinsic);
                };
                Ok(count)
            }
            Self::ProofTransaction(transaction) => Ok(transaction.extension_count()),
        }
    }

    // laws: unverified -- reads extrinsic parts through foreign Metadata or Transaction handle
    /// Returns whether extrinsics of `version` are accepted.
    fn supports_version(self, version: u8) -> Result<bool, CursorError> {
        match self {
            Self::Metadata(metadata) => {
                let header = metadata.extrinsic_header()?;
                Ok(message::supports_version(header.supported_versions, version))
            }
            Self::ProofTransaction(transaction) => {
                Ok(version == transaction.parts().view().extrinsic().version)
            }
        }
    }

    // laws: unverified -- reads extrinsic parts through foreign Metadata or Transaction handle
    /// Reads the address or the signature at the front of `encoded`.
    fn signer_part(self, kind: SignerPart, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        match self {
            Self::Metadata(metadata) => {
                let header = metadata.extrinsic_header()?;
                let type_id = match kind {
                    SignerPart::Address => header.address_ty,
                    SignerPart::Signature => header.signature_ty,
                };
                decode_value(metadata, type_id, encoded)
            }
            Self::ProofTransaction(transaction) => {
                let view = transaction.parts().view();
                let reference = match kind {
                    SignerPart::Address => view.extrinsic().address_ty,
                    SignerPart::Signature => view.extrinsic().signature_ty,
                };
                let type_id = view.type_id(reference)?;
                decode_value(view, type_id, encoded)
            }
        }
    }

    // laws: unverified -- reads extrinsic parts through foreign Metadata or Transaction handle
    /// Reads the value of extension `index` at the front of `encoded`.
    fn extension<'input>(
        self,
        index: u32,
        encoded: &'input [u8],
    ) -> Result<ExtensionDecoded<'bytes, 'input>, CursorError> {
        match self {
            Self::Metadata(metadata) => {
                let Ok(extensions) = metadata.transaction_extension_cursor() else {
                    return Err(CursorError::UnsupportedExtrinsicVersion);
                };
                let item =
                    extensions.at(index).next(metadata)?.ok_or(CursorError::MalformedExtrinsic)?;
                let decoded = decode_value(metadata, item.ty, encoded)?;
                Ok(ExtensionDecoded {
                    identifier: item.identifier,
                    type_id: item.ty,
                    encoded: decoded.encoded,
                })
            }
            Self::ProofTransaction(transaction) => {
                let Ok(position) = usize::try_from(index) else {
                    return Err(CursorError::MalformedExtrinsic);
                };
                let item = transaction.extension_at(position)?;
                let value = encoded
                    .get(..item.explicit.len())
                    .filter(|value| *value == item.explicit)
                    .ok_or(CursorError::MalformedExtrinsic)?;
                Ok(ExtensionDecoded {
                    identifier: item.identifier,
                    type_id: item.explicit_type_id,
                    encoded: value,
                })
            }
        }
    }

    // laws: unverified -- reads extrinsic parts through foreign Metadata or Transaction handle
    /// Reads the call at the front of `encoded`.
    fn call(self, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        match self {
            Self::Metadata(metadata) => decode_value(metadata, metadata.call_ty(), encoded),
            Self::ProofTransaction(transaction) => {
                if encoded != transaction.call() {
                    return Err(CursorError::MalformedExtrinsic);
                }
                Ok(Decoded { type_id: transaction.parts().view().call_ty(), encoded })
            }
        }
    }
}

/// The parts of a signed extrinsic before its extension values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SignerPart {
    /// The address.
    Address,
    /// The signature.
    Signature,
}

/// The wire format selected by an extrinsic's version byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    /// Bare version 4 (`0x04`) or 5 (`0x05`): call only.
    Bare,
    /// General version 5 (`0x45`): extension version byte, extensions, then call.
    General,
    /// Signed version 4 (`0x84`): address, signature, extensions, then call.
    Signed,
}

/// Where a walk of an extrinsic is: integers only, checked against the extrinsic at each step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct ExtrinsicCursor {
    /// Bytes not yet read, from the end of the extrinsic.
    pub remaining: u32,
    /// Extensions of a signed or general extrinsic; zero for a bare one.
    pub extension_count: u32,
    /// The next extension to read.
    pub extension_index: u32,
    /// What the next step reads: the address, signature, extensions, call, or nothing. A
    /// whole word, so a stored cursor has no padding a caller could leave undefined.
    pub stage: u32,
}

const _: () = assert!(
    size_of::<ExtrinsicCursor>() == 16 && align_of::<ExtrinsicCursor>() == align_of::<u32>(),
    "an extrinsic cursor is four words with no padding",
);

impl ExtrinsicCursor {
    // laws: unverified -- decodes extrinsic wire bytes through foreign metadata or proof handle
    /// Returns a cursor at the first part of `encoded`, a length-prefixed extrinsic: version 4
    /// or 5 bare, version 5 general (`0x45`, extension version 0), or version 4 signed, that
    /// `decoder` accepts.
    pub fn open(decoder: Decoder<'_, '_>, encoded: &[u8]) -> Result<Self, CursorError> {
        Self::start(decoder, encoded)
    }

    // laws: unverified -- decodes extrinsic wire bytes through foreign metadata or proof handle
    /// Returns a cursor at the first part of `encoded`, once every part of it is one the proof
    /// `transaction` types and the transaction's own extension values and call.
    pub fn new_proof_transaction(
        transaction: &Transaction<'_>,
        encoded: &[u8],
    ) -> Result<Self, CursorError> {
        let decoder = Decoder::ProofTransaction(transaction);
        let initialized = Self::open(decoder, encoded)?;
        let mut validation = initialized;
        // Bound: each pass advances past one part of `encoded` until `STAGE_DONE` returns `None`.
        while validation.next(decoder, encoded)?.is_some() {}
        Ok(initialized)
    }

    // laws: unverified -- decodes extrinsic wire bytes through foreign metadata or proof handle
    /// Returns a cursor at the first part of `encoded` against a compact [`MetadataView`].
    pub fn new_metadata_view(
        metadata: &MetadataView<'_, '_>,
        encoded: &[u8],
    ) -> Result<Self, CursorError> {
        Self::start(ViewDecode(metadata), encoded)
    }

    // laws: unverified -- decodes extrinsic wire bytes through foreign metadata or proof handle
    /// Returns a cursor at the first part of `encoded`, validated against compact [`ProofParts`].
    pub fn new_proof_parts(
        parts: &ProofParts<'_, '_>,
        encoded: &[u8],
    ) -> Result<Self, CursorError> {
        let initialized = Self::start(parts, encoded)?;
        let mut validation = initialized;
        // Bound: each pass advances past one part of `encoded` until `STAGE_DONE` returns `None`.
        while validation.advance(parts, encoded)?.is_some() {}
        Ok(initialized)
    }

    // laws: unverified -- decodes extrinsic wire bytes through foreign metadata or proof handle
    /// Returns the next part of `encoded` against a compact [`MetadataView`].
    pub fn next_metadata_view<'bytes>(
        &mut self,
        metadata: &MetadataView<'bytes, '_>,
        encoded: &'bytes [u8],
    ) -> Result<Option<Part<'bytes>>, CursorError> {
        self.advance(ViewDecode(metadata), encoded)
    }

    // laws: unverified -- decodes extrinsic wire bytes through foreign metadata or proof handle
    /// Returns the next part of `encoded` against compact [`ProofParts`].
    pub fn next_proof_parts<'bytes>(
        &mut self,
        parts: &ProofParts<'bytes, '_>,
        encoded: &'bytes [u8],
    ) -> Result<Option<Part<'bytes>>, CursorError> {
        self.advance(parts, encoded)
    }

    // laws: unverified -- decodes extrinsic wire bytes through foreign metadata or proof handle
    /// Returns the next part of `encoded`, the extrinsic the cursor was made for, or `None`
    /// after the call. The cursor moves only on success.
    pub fn next<'bytes>(
        &mut self,
        decoder: Decoder<'_, 'bytes>,
        encoded: &'bytes [u8],
    ) -> Result<Option<Part<'bytes>>, CursorError> {
        self.advance(decoder, encoded)
    }

    /// Starts a walk using the decoder's version and extension facts.
    fn start<'bytes, D: Decode<'bytes>>(decoder: D, encoded: &[u8]) -> Result<Self, CursorError> {
        let Ok((inner_len, input)) = sequence::decode_length(encoded) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        if input.len() != inner_len {
            return Err(CursorError::MalformedExtrinsic);
        }
        let [version_byte, rest @ ..] = input else { return Err(CursorError::MalformedExtrinsic) };
        let version = version_byte & VERSION_MASK;
        let format = match version_byte & KIND_MASK {
            BARE if version == message::SIGNED_VERSION || version == VERSION_5 => Format::Bare,
            GENERAL if version == VERSION_5 => Format::General,
            SIGNED if version == message::SIGNED_VERSION => Format::Signed,
            _ => return Err(CursorError::UnsupportedExtrinsicVersion),
        };
        if !decoder.supports_version(version)? {
            return Err(CursorError::UnsupportedExtrinsicVersion);
        }
        let (rest, extension_count, stage) = match format {
            Format::Bare => (rest, 0, STAGE_CALL),
            Format::General => {
                let [extension_version, after_version @ ..] = rest else {
                    return Err(CursorError::MalformedExtrinsic);
                };
                if *extension_version != GENERAL_EXTENSION_VERSION {
                    return Err(CursorError::UnsupportedExtrinsicVersion);
                }
                (after_version, decoder.extension_count()?, STAGE_EXTENSION)
            }
            Format::Signed => (rest, decoder.extension_count()?, STAGE_ADDRESS),
        };
        let Ok(remaining) = u32::try_from(rest.len()) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        let Ok(extension_count) = u32::try_from(extension_count) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        Ok(Self { remaining, extension_count, extension_index: 0, stage })
    }

    /// Validates the cursor before reading and committing its next part.
    fn advance<'bytes, D: Decode<'bytes>>(
        &mut self,
        decoder: D,
        encoded: &'bytes [u8],
    ) -> Result<Option<Part<'bytes>>, CursorError> {
        let reads_extensions =
            matches!(self.stage, STAGE_ADDRESS | STAGE_SIGNATURE | STAGE_EXTENSION);
        let count = if self.extension_count != 0 || reads_extensions {
            let Ok(count) = u32::try_from(decoder.extension_count()?) else {
                return Err(CursorError::MalformedExtrinsic);
            };
            count
        } else {
            0
        };
        if !self.is_valid(encoded.len(), count) {
            return Err(CursorError::InvalidCursor);
        }
        let mut staged = *self;
        let part = staged.decode(decoder, encoded)?;
        *self = staged;
        Ok(part)
    }

    /// Returns whether the cursor is one a walk of an extrinsic of `encoded_len` bytes reaches,
    /// with `authenticated_count` extensions.
    fn is_valid(self, encoded_len: usize, authenticated_count: u32) -> bool {
        let Some(available) = encoded_len.checked_sub(MIN_EXTRINSIC_BYTES) else { return false };
        let Ok(remaining) = usize::try_from(self.remaining) else { return false };
        if remaining > available {
            return false;
        }
        match self.stage {
            STAGE_ADDRESS | STAGE_SIGNATURE => {
                self.extension_count == authenticated_count && self.extension_index == 0
            }
            STAGE_EXTENSION => {
                self.extension_count == authenticated_count
                    && self.extension_index <= self.extension_count
            }
            STAGE_CALL => self.extension_count == 0 && self.extension_index == 0,
            STAGE_DONE => {
                let counted =
                    self.extension_count == 0 || self.extension_count == authenticated_count;
                let finished = self.remaining == 0 && self.extension_index == self.extension_count;
                finished && counted
            }
            _ => false,
        }
    }

    /// Reads the next part, moving this cursor.
    fn decode<'input, D: Decode<'input>>(
        &mut self,
        decoder: D,
        input: &'input [u8],
    ) -> Result<Option<Part<'input>>, CursorError> {
        let Ok(remaining) = usize::try_from(self.remaining) else {
            return Err(CursorError::InvalidCursor);
        };
        let start = input.len().checked_sub(remaining).ok_or(CursorError::InvalidCursor)?;
        let encoded = input.get(start..).ok_or(CursorError::InvalidCursor)?;
        // Bound: runs at most two passes, transitioning `STAGE_EXTENSION` to `STAGE_CALL` once.
        loop {
            match self.stage {
                STAGE_ADDRESS => {
                    self.stage = STAGE_SIGNATURE;
                    let decoded = decoder.signer_part(SignerPart::Address, encoded)?;
                    return self.part(&PartKind::Address, &decoded).map(Some);
                }
                STAGE_SIGNATURE => {
                    self.stage = STAGE_EXTENSION;
                    let decoded = decoder.signer_part(SignerPart::Signature, encoded)?;
                    return self.part(&PartKind::Signature, &decoded).map(Some);
                }
                STAGE_EXTENSION => {
                    if self.extension_index >= self.extension_count {
                        self.stage = STAGE_CALL;
                        continue;
                    }
                    let extension = decoder.extension(self.extension_index, encoded)?;
                    self.extension_index = self.extension_index.saturating_add(1);
                    let decoded =
                        Decoded { type_id: extension.type_id, encoded: extension.encoded };
                    return self
                        .part(&PartKind::Extension(extension.identifier), &decoded)
                        .map(Some);
                }
                STAGE_CALL => {
                    self.stage = STAGE_DONE;
                    let decoded = decoder.call(encoded)?;
                    let part = self.part(&PartKind::Call, &decoded)?;
                    if self.remaining != 0 {
                        return Err(CursorError::MalformedExtrinsic);
                    }
                    return Ok(Some(part));
                }
                STAGE_DONE => return Ok(None),
                _ => return Err(CursorError::InvalidCursor),
            }
        }
    }

    /// Returns the part `kind` of `decoded`, and takes its bytes from those remaining.
    fn part<'bytes>(
        &mut self,
        kind: &PartKind<'bytes>,
        decoded: &Decoded<'bytes>,
    ) -> Result<Part<'bytes>, CursorError> {
        let Ok(len) = u32::try_from(decoded.encoded.len()) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        self.remaining = self.remaining.checked_sub(len).ok_or(CursorError::MalformedExtrinsic)?;
        Ok(Part { kind: *kind, type_id: decoded.type_id, encoded: decoded.encoded })
    }
}

/// Splits the value of `type_id` from the front of `encoded`.
// reason: keeps `walk::decode` out of `Decoder::signer_part` so both arms share one call and
// never place two `[Children; 65]` arrays on the `runtime_extrinsic_cursor_next` stack frame.
#[inline(never)]
fn decode_value<'input>(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    encoded: &'input [u8],
) -> Result<Decoded<'input>, CursorError> {
    let (value, _) = walk::decode(resolver, type_id, encoded)?;
    Ok(Decoded { type_id, encoded: value })
}
