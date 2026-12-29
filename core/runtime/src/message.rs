//! The bytes a transaction signs: its signing payload, and the signing message that is the
//! payload itself up to 256 bytes and its BLAKE2b-256 above.
//!
//! Spec: `sp_runtime::generic::SignedPayload::using_encoded`.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash;
use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::decode::open::{Metadata, MetadataView};
use bittensor_metadata::proof::parts;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::value::{WalkError, walk};

use crate::extrinsic;

const _: () = assert!(
    hash::BLAKE2_256_BYTES <= extrinsic::MAX_SIGNING_MESSAGE_BYTES,
    "a signing message buffer holds the hash of a long payload"
);

/// The identifier of the extension whose implicit value is the transaction version.
const CHECK_TX_VERSION: &[u8] = b"CheckTxVersion";

/// Bytes of a spec or transaction version.
const VERSION_BYTES: usize = size_of::<u32>();

/// The parts of a payload: the call, the extension values and the implicit values.
const PAYLOAD_PARTS: usize = 3;

/// The extrinsic version a signed transaction is encoded in.
pub(crate) const SIGNED_VERSION: u8 = 4;

/// Reasons a signing message is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageError {
    /// The output is shorter than the message.
    OutputTooSmall {
        /// Bytes of the message.
        required: usize,
    },
}

impl fmt::Display for MessageError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OutputTooSmall { required } => {
                write!(f, "signing message output buffer requires {required} bytes")
            }
        }
    }
}

impl Error for MessageError {}

/// Reasons an unshortened signing payload is not streamed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedError {
    /// The payload's byte length overflows or exceeds [`extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES`].
    TooLarge,
}

impl fmt::Display for FeedError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::TooLarge => {
                f.write_str("unshortened signing payload exceeds the maximum byte length")
            }
        }
    }
}

impl Error for FeedError {}

/// Reasons a transaction's signing message is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionMessageError {
    /// The output is shorter than the message.
    OutputTooSmall {
        /// Bytes of the message.
        required: usize,
    },
    /// The payload's length overflows.
    TooLarge,
}

impl fmt::Display for TransactionMessageError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OutputTooSmall { required } => {
                write!(f, "transaction signing message output buffer requires {required} bytes")
            }
            Self::TooLarge => f.write_str("transaction signing payload length overflows usize"),
        }
    }
}

impl Error for TransactionMessageError {}

/// Reasons the extension and implicit values of a transaction do not fit the metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignedExtensionsError {
    /// A transaction extension of the metadata is unreadable.
    InvalidExtension(ViewError),
    /// The extrinsic metadata is unreadable.
    InvalidHeader(QueryError),
    /// An extension or implicit value is not a value of its type.
    InvalidValue(WalkError),
    /// The implicit value of `CheckSpecVersion` is not the metadata's spec version.
    SpecVersionMismatch,
    /// The implicit value of `CheckTxVersion` is not the metadata's transaction version.
    TransactionVersionMismatch,
    /// Bytes follow the last extension or implicit value.
    UnexpectedTrailingBytes,
    /// The metadata has no transaction extensions for extrinsic version 4.
    UnsupportedExtrinsicVersion,
}

impl From<ViewError> for SignedExtensionsError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: ViewError) -> Self {
        Self::InvalidExtension(source)
    }
}

impl From<QueryError> for SignedExtensionsError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: QueryError) -> Self {
        Self::InvalidHeader(source)
    }
}

impl From<WalkError> for SignedExtensionsError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: WalkError) -> Self {
        Self::InvalidValue(source)
    }
}

impl fmt::Display for SignedExtensionsError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidExtension(_) => "metadata transaction extension is unreadable",
            Self::InvalidHeader(_) => "extrinsic metadata header is unreadable",
            Self::InvalidValue(_) => "signed extension or implicit value does not match its type",
            Self::SpecVersionMismatch => {
                "CheckSpecVersion implicit value does not match metadata spec version"
            }
            Self::TransactionVersionMismatch => {
                "CheckTxVersion implicit value does not match metadata transaction version"
            }
            Self::UnexpectedTrailingBytes => {
                "trailing bytes follow the signed extension or implicit values"
            }
            Self::UnsupportedExtrinsicVersion => {
                "metadata has no transaction extensions for extrinsic version 4"
            }
        })
    }
}

impl Error for SignedExtensionsError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidExtension(source) => Some(source),
            Self::InvalidHeader(source) => Some(source),
            Self::InvalidValue(source) => Some(source),
            Self::SpecVersionMismatch
            | Self::TransactionVersionMismatch
            | Self::UnexpectedTrailingBytes
            | Self::UnsupportedExtrinsicVersion => None,
        }
    }
}

/// Reasons a transaction's signing payload or message is not written from validated values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadError {
    /// The call is not a value of the metadata's call type.
    InvalidCall(WalkError),
    /// The extension or implicit values do not fit the metadata.
    InvalidSignedExtensions(SignedExtensionsError),
    /// The output is shorter than the payload or message.
    OutputTooSmall {
        /// Bytes of the payload or message.
        required: usize,
    },
    /// The payload's length overflows.
    TooLarge,
}

impl From<WalkError> for PayloadError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: WalkError) -> Self {
        Self::InvalidCall(source)
    }
}

impl From<SignedExtensionsError> for PayloadError {
    // laws: unverified -- wraps extension error containing foreign bittensor_metadata types
    fn from(source: SignedExtensionsError) -> Self {
        Self::InvalidSignedExtensions(source)
    }
}

impl fmt::Display for PayloadError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidCall(_) => {
                f.write_str("transaction call does not match the metadata call type")
            }
            Self::InvalidSignedExtensions(_) => {
                f.write_str("transaction signed extensions do not fit the metadata")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "signing payload output buffer requires {required} bytes")
            }
            Self::TooLarge => f.write_str("transaction signing payload length overflows usize"),
        }
    }
}

impl Error for PayloadError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidCall(source) => Some(source),
            Self::InvalidSignedExtensions(source) => Some(source),
            Self::OutputTooSmall { required: _ } | Self::TooLarge => None,
        }
    }
}

/// The call, extension and implicit values of a transaction, in payload order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Payload<'bytes> {
    /// The encoded call.
    pub call: &'bytes [u8],
    /// The explicit extension values, in metadata order.
    pub extension: &'bytes [u8],
    /// The implicit extension values, in metadata order.
    pub implicit: &'bytes [u8],
}

impl Payload<'_> {
    /// Returns the bytes of the payload.
    ///
    /// # Errors
    ///
    /// `None` when the length overflows.
    #[must_use]
    pub const fn byte_len(&self) -> Option<usize> {
        payload_len(self.call.len(), self.extension.len(), self.implicit.len())
    }

    /// Returns the bytes of the payload when it fits within
    /// [`extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES`].
    ///
    /// # Errors
    ///
    /// `None` when the length overflows or exceeds [`extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES`].
    #[must_use]
    pub const fn unshortened_byte_len(&self) -> Option<usize> {
        match self.byte_len() {
            Some(total) if total <= extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES => Some(total),
            _ => None,
        }
    }

    // laws: unverified -- streams payload slices into generic caller callback
    /// Streams the raw unshortened payload (`call`, `extension`, `implicit`) into `sink` without
    /// applying the 256-byte BLAKE2b-256 shortening rule.
    ///
    /// Fails before invoking `sink` when the length overflows or exceeds
    /// [`extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES`].
    pub fn feed<F: FnMut(&[u8])>(&self, sink: &mut F) -> Result<(), FeedError> {
        if self.unshortened_byte_len().is_none() {
            return Err(FeedError::TooLarge);
        }
        for part in self.parts() {
            if !part.is_empty() {
                sink(part);
            }
        }
        Ok(())
    }

    /// Returns the parts in payload order.
    const fn parts(&self) -> [&[u8]; PAYLOAD_PARTS] {
        [self.call, self.extension, self.implicit]
    }
}

/// Extension and implicit values that, in metadata order, are one value of each transaction
/// extension's type and implicit type, with the metadata's spec and transaction versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignedExtensions<'bytes> {
    /// The explicit values.
    extension: &'bytes [u8],
    /// The implicit values.
    implicit: &'bytes [u8],
}

impl<'bytes> SignedExtensions<'bytes> {
    // laws: unverified -- validates extension slices against foreign metadata handle
    /// Checks `extension` and `implicit` against the transaction extensions of `metadata`.
    pub fn validate(
        metadata: &Metadata<'_>,
        extension: &'bytes [u8],
        implicit: &'bytes [u8],
    ) -> Result<Self, SignedExtensionsError> {
        Self::validate_in_view(&metadata.view(), extension, implicit)
    }

    // laws: unverified -- validates extension slices against foreign metadata handle
    /// Validates `extension` and `implicit` against a borrowed [`MetadataView`].
    pub fn validate_in_view(
        metadata: &MetadataView<'_, '_>,
        extension: &'bytes [u8],
        implicit: &'bytes [u8],
    ) -> Result<Self, SignedExtensionsError> {
        let header = metadata.extrinsic_header()?;
        if !supports_version(header.supported_versions, SIGNED_VERSION) {
            return Err(SignedExtensionsError::UnsupportedExtrinsicVersion);
        }
        let Ok(mut extensions) = metadata.transaction_extension_cursor() else {
            return Err(SignedExtensionsError::UnsupportedExtrinsicVersion);
        };
        let mut extension_rest = extension;
        let mut implicit_rest = implicit;
        // Bound: each pass consumes one transaction extension from `extensions` until empty.
        while let Some(item) = extensions.next_in_view(metadata)? {
            let (_, after_extension) = walk::decode(metadata, item.ty, extension_rest)?;
            extension_rest = after_extension;
            let (value, after_implicit) = walk::decode(metadata, item.implicit, implicit_rest)?;
            implicit_rest = after_implicit;
            if let Some(mismatch) = version_mismatch(item.identifier, value, metadata) {
                return Err(mismatch);
            }
        }
        if !extension_rest.is_empty() || !implicit_rest.is_empty() {
            return Err(SignedExtensionsError::UnexpectedTrailingBytes);
        }
        Ok(Self { extension, implicit })
    }

    /// Returns the explicit values.
    #[must_use]
    pub const fn extension(&self) -> &'bytes [u8] {
        self.extension
    }

    /// Returns the implicit values.
    #[must_use]
    pub const fn implicit(&self) -> &'bytes [u8] {
        self.implicit
    }

    /// Returns the payload of `call` with these values.
    #[must_use]
    pub const fn payload(&self, call: &'bytes [u8]) -> Payload<'bytes> {
        Payload { call, extension: self.extension, implicit: self.implicit }
    }
}

// laws: unverified -- copies or hashes payload slices through core::slice and blake2b
/// Writes the signing message of `payload` to `output`, and returns its length.
pub fn write(payload: &[u8], output: &mut [u8]) -> Result<usize, MessageError> {
    of_parts(&[payload], payload.len(), output)
}

// laws: unverified -- copies or hashes payload slices through core::slice and blake2b
/// Writes the signing message of the transaction `payload` to `output`, and returns its length.
pub fn write_transaction(
    payload: &Payload<'_>,
    output: &mut [u8],
) -> Result<usize, TransactionMessageError> {
    let total = payload.byte_len().ok_or(TransactionMessageError::TooLarge)?;
    of_parts(&payload.parts(), total, output).map_err(
        |MessageError::OutputTooSmall { required }| TransactionMessageError::OutputTooSmall {
            required,
        },
    )
}

// laws: unverified -- streams signing message chunks into generic caller callback
/// Formats the signing message of the transaction `payload` into a caller sink of capacity
/// `output_len` bytes, invoking `write(offset, chunk)` only after confirming the full message fits.
pub fn write_transaction_with<F: FnMut(usize, &[u8])>(
    payload: &Payload<'_>,
    output_len: usize,
    mut write: F,
) -> Result<usize, TransactionMessageError> {
    let total = payload.byte_len().ok_or(TransactionMessageError::TooLarge)?;
    let parts = payload.parts();
    if is_direct(total) {
        if output_len < total {
            return Err(TransactionMessageError::OutputTooSmall { required: total });
        }
        let mut offset: usize = 0;
        for part in parts {
            if !part.is_empty() {
                write(offset, part);
                // reason: `total <= MAX_SIGNING_MESSAGE_BYTES` is checked above.
                offset = offset.saturating_add(part.len());
            }
        }
        return Ok(offset);
    }
    if output_len < hash::BLAKE2_256_BYTES {
        return Err(TransactionMessageError::OutputTooSmall { required: hash::BLAKE2_256_BYTES });
    }
    let mut digest = [0_u8; hash::BLAKE2_256_BYTES];
    hash_parts(&parts, &mut digest);
    write(0, &digest);
    Ok(hash::BLAKE2_256_BYTES)
}

// laws: unverified -- copies or hashes payload slices through core::slice and blake2b
/// Writes the signing message of the transaction `payload` to `output`, which always holds it,
/// and returns it.
///
/// # Errors
///
/// `None` when the payload's length overflows.
pub fn write_transaction_fixed<'output>(
    payload: &Payload<'_>,
    output: &'output mut [u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES],
) -> Option<&'output [u8]> {
    let total = payload.byte_len()?;
    let parts = payload.parts();
    if is_direct(total) {
        let written = extrinsic::concatenate(&parts, output)?;
        return output.get(..written);
    }
    let (digest, _) = output.split_first_chunk_mut::<{ hash::BLAKE2_256_BYTES }>()?;
    hash_parts(&parts, digest);
    Some(digest)
}

// laws: unverified -- validates payload against foreign metadata and writes output slice
/// Writes the signing message of the transaction `payload` to `output` once the call is a value
/// of the call type and the extension values fit the metadata, and returns its length.
pub fn write_validated_transaction(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    output: &mut [u8],
) -> Result<usize, PayloadError> {
    write_validated_transaction_in_view(&metadata.view(), payload, output)
}

// laws: unverified -- validates payload against foreign metadata and writes output slice
/// Writes the signing message of the transaction `payload` against a borrowed [`MetadataView`].
pub fn write_validated_transaction_in_view(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    output: &mut [u8],
) -> Result<usize, PayloadError> {
    walk::validate(metadata, metadata.call_ty(), payload.call)?;
    let signed = SignedExtensions::validate_in_view(metadata, payload.extension, payload.implicit)?;
    let validated = signed.payload(payload.call);
    let total = validated.byte_len().ok_or(PayloadError::TooLarge)?;
    of_parts(&validated.parts(), total, output).map_err(
        |MessageError::OutputTooSmall { required }| PayloadError::OutputTooSmall { required },
    )
}

// laws: unverified -- validates payload against foreign metadata and writes output slice
/// Writes the signing payload of the transaction `payload`, the call then the extension and
/// implicit values, to `output` once they are valid, and returns its length.
pub fn write_payload(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    output: &mut [u8],
) -> Result<usize, PayloadError> {
    write_payload_in_view(&metadata.view(), payload, output)
}

// laws: unverified -- validates payload against foreign metadata and writes output slice
/// Writes the signing payload of the transaction `payload` against a borrowed [`MetadataView`].
pub fn write_payload_in_view(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    output: &mut [u8],
) -> Result<usize, PayloadError> {
    walk::validate(metadata, metadata.call_ty(), payload.call)?;
    let signed = SignedExtensions::validate_in_view(metadata, payload.extension, payload.implicit)?;
    let validated = signed.payload(payload.call);
    let total = validated.byte_len().ok_or(PayloadError::TooLarge)?;
    if output.len() < total {
        return Err(PayloadError::OutputTooSmall { required: total });
    }
    extrinsic::concatenate(&validated.parts(), output)
        .ok_or(PayloadError::OutputTooSmall { required: total })
}

/// Returns the mismatch of the implicit `value` of the extension `identifier` when it is a
/// version other than the metadata states.
fn version_mismatch(
    identifier: &[u8],
    value: &[u8],
    metadata: &MetadataView<'_, '_>,
) -> Option<SignedExtensionsError> {
    let (expected, mismatch) = match identifier {
        parts::CHECK_SPEC_VERSION => {
            (metadata.spec_version(), SignedExtensionsError::SpecVersionMismatch)
        }
        CHECK_TX_VERSION => {
            (metadata.transaction_version(), SignedExtensionsError::TransactionVersionMismatch)
        }
        _ => return None,
    };
    if is_version(value, expected) { None } else { Some(mismatch) }
}

/// Writes the signing message of the payload `parts`, `total` bytes long, to `output`: the parts
/// up to 256 bytes, else their BLAKE2b-256. Returns its length.
pub(crate) fn of_parts(
    parts: &[&[u8]],
    total: usize,
    output: &mut [u8],
) -> Result<usize, MessageError> {
    if is_direct(total) {
        let too_small = MessageError::OutputTooSmall { required: total };
        if output.len() < total {
            return Err(too_small);
        }
        return extrinsic::concatenate(parts, output).ok_or(too_small);
    }
    let Some(digest) = output.first_chunk_mut::<{ hash::BLAKE2_256_BYTES }>() else {
        return Err(MessageError::OutputTooSmall { required: hash::BLAKE2_256_BYTES });
    };
    hash_parts(parts, digest);
    Ok(hash::BLAKE2_256_BYTES)
}

/// Returns the sum of the three part lengths.
/// # Errors
/// `None` when the payload length overflows.
#[must_use]
pub const fn payload_len(call: usize, extension: usize, implicit: usize) -> Option<usize> {
    match call.checked_add(extension) {
        Some(head) => head.checked_add(implicit),
        None => None,
    }
}

/// Whether a signing message uses its payload directly.
#[must_use]
pub const fn is_direct(total: usize) -> bool {
    total <= extrinsic::MAX_SIGNING_MESSAGE_BYTES
}

/// The explicit and implicit extension values of a signing payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExtensionValues<'bytes> {
    /// The encoded explicit values, in metadata order.
    pub explicit: &'bytes [u8],
    /// The encoded implicit values, in metadata order.
    pub implicit: &'bytes [u8],
}

impl ExtensionValues<'_> {
    // laws: unverified -- copies extension slices into mutable output via core::slice
    /// Writes the extension values after an encoded call in a direct signing message.
    /// # Errors
    /// `None` when the output cannot hold both values. It may then hold the explicit values.
    pub fn write(&self, output: &mut [u8]) -> Option<usize> {
        extrinsic::concatenate(&[self.explicit, self.implicit], output)
    }

    // laws: unverified -- updates foreign bittensor_crypto Blake2b hasher state
    /// Completes the digest of the encoded call with the extension values in order.
    pub fn digest(
        &self,
        state: &mut Blake2b<{ hash::BLAKE2_256_BYTES }>,
        output: &mut [u8; hash::BLAKE2_256_BYTES],
    ) {
        state.update_public(self.explicit);
        state.update_public(self.implicit);
        state.finalize_public(output);
    }
}

/// Writes the BLAKE2b-256 of the concatenated `parts` to `digest`.
fn hash_parts(parts: &[&[u8]], digest: &mut [u8; hash::BLAKE2_256_BYTES]) {
    Blake2b::<{ hash::BLAKE2_256_BYTES }>::hash_parts_public(parts, digest);
}

/// Whether `versions` holds `version` without linking `core::slice::memchr`.
pub(crate) fn supports_version(versions: &[u8], version: u8) -> bool {
    for &supported in versions {
        if supported == version {
            return true;
        }
    }
    false
}

/// Returns whether `value` is the little-endian `u32` `expected`.
fn is_version(value: &[u8], expected: u32) -> bool {
    <[u8; VERSION_BYTES]>::try_from(value).is_ok_and(|bytes| u32::from_le_bytes(bytes) == expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex32(text: &str) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        // reason: the hex text holds the 32 pairs.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    /// Returns `size` bytes whose byte `i` is the low byte of `i`.
    fn counting(size: usize) -> [u8; 4096] {
        let mut bytes = [0_u8; 4096];
        for (index, byte) in bytes.iter_mut().enumerate().take(size) {
            *byte = index.to_le_bytes()[0];
        }
        bytes
    }

    #[test]
    fn signing_message_hashes_above_256_bytes() {
        let oracle = [
            None,
            None,
            Some("45f7f084c30bac7cbae2e1963bc6e6b0d8cb227a12927e97fb941d288fb1f9a3"),
            Some("81baab4ea5d75a0aa53b8780ae5dbd7c8dac7f07e7c103644399492bb9ea6f87"),
        ];
        let payload = counting(4096);
        // reason: one oracle entry per size.
        for (size, oracle_hash) in [255, 256, 257, 4096].into_iter().zip(oracle) {
            let mut output = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
            let (head, tail) = payload[..size].split_at_checked(size / 2).unwrap();
            let written = of_parts(&[head, tail], size, &mut output).unwrap();
            match oracle_hash {
                None => {
                    assert_eq!(written, size);
                    assert_eq!(&output[..written], &payload[..size]);
                }
                Some(oracle_hash) => {
                    assert_eq!(written, 32);
                    let mut expected = [0_u8; 32];
                    hash::blake2_256(&payload[..size], &mut expected);
                    assert_eq!(output[..32], expected);
                    assert_eq!(output[..32], hex32(oracle_hash));
                }
            }
        }
    }

    #[test]
    fn signing_message_reports_the_length_it_needs() {
        let payload = counting(300);
        let mut short = [0xA5_u8; 31];
        assert_eq!(
            write(&payload[..300], &mut short),
            Err(MessageError::OutputTooSmall { required: 32 })
        );
        assert_eq!(
            write(&payload[..40], &mut short),
            Err(MessageError::OutputTooSmall { required: 40 })
        );
        assert_eq!(short, [0xA5; 31]);
        let call = [1_u8; 10];
        let parts = Payload { call: &call, extension: &call, implicit: &call };
        assert_eq!(
            write_transaction(&parts, &mut short[..29]),
            Err(TransactionMessageError::OutputTooSmall { required: 30 })
        );
        assert_eq!(write_transaction(&parts, &mut [0; 30]), Ok(30));
    }

    #[test]
    fn payload_length_adds_every_part_and_rejects_both_overflows() {
        let maximum = usize::MAX;
        assert_eq!(payload_len(0, 0, 0), Some(0));
        assert_eq!(payload_len(255, 1, 1), Some(257));
        assert_eq!(payload_len(1, 4096, 255), Some(4352));
        assert_eq!(payload_len(maximum - 2, 1, 1), Some(maximum));
        assert_eq!(payload_len(maximum, 1, 0), None);
        assert_eq!(payload_len(1, maximum, 0), None);
        assert_eq!(payload_len(maximum, 0, 1), None);
        assert_eq!(payload_len(0, maximum, 1), None);
        assert_eq!(payload_len(maximum - 1, 1, 1), None);
    }

    #[test]
    fn implicit_fields_bind_distinct_signing_messages() {
        let call = [0x11_u8; 184];
        let mut implicit = [0x22_u8; 73];
        let mut baseline = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
        let parts = Payload { call: &call, extension: &[], implicit: &implicit };
        let baseline_len = write_transaction_fixed(&parts, &mut baseline).unwrap().len();
        assert_eq!(baseline_len, 32);
        for offset in [8, 40, 72] {
            implicit[offset] ^= 1;
            let mut changed = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
            let changed_parts = Payload { call: &call, extension: &[], implicit: &implicit };
            let changed_message = write_transaction_fixed(&changed_parts, &mut changed).unwrap();
            assert_eq!(changed_message.len(), baseline_len);
            assert_ne!(changed_message, &baseline[..baseline_len]);
            implicit[offset] ^= 1;
        }
    }
}
