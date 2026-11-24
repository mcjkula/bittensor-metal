//! Bare and signed extrinsics: the length-prefixed version byte, then for a signed extrinsic the
//! address, signature and extension values, then the call.
//!
//! Spec: `sp_runtime::generic::UncheckedExtrinsic::encode`, versions 4 and 5.

use core::slice;

use crypto::secp256k1::ecdsa;
use crypto::{ed25519, sr25519, ss58};
use metadata::decode::QueryError;
use metadata::decode::open::{Metadata, MetadataView};
use metadata::value::{WalkError, walk};
use scale::compact;

use crate::extrinsic::encoding::{self, TagError, VariantError};
use crate::extrinsic::message::{self, Payload, SignedExtensions, SignedExtensionsError};
use crate::extrinsic::{self, SigningScheme};

pub mod in_place;

/// The version byte of a signed version 4 extrinsic: the signed bit and the version.
pub(crate) const SIGNED_VERSION_BYTE: u8 = 0x80 | message::SIGNED_VERSION;

/// The general extrinsic version a bare extrinsic may also take.
const BARE_VERSION_5: u8 = 5;

/// Bytes required to SCALE-compact-encode any `u32` length prefix.
pub(crate) const MAX_COMPACT_U32_BYTES: usize = 1 + size_of::<u32>();

const _: () = assert!(
    compact::byte_len(0xFFFF_FFFF) == MAX_COMPACT_U32_BYTES,
    "a compact u32 fits in five bytes"
);

/// A signature of one scheme, the value of a `MultiSignature` variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiSignature<'bytes> {
    /// An Ed25519 signature.
    Ed25519(&'bytes [u8; ed25519::SIGNATURE_BYTES]),
    /// An sr25519 signature.
    Sr25519(&'bytes [u8; sr25519::SIGNATURE_BYTES]),
    /// A recoverable ECDSA signature: r, s and the recovery id.
    Ecdsa(&'bytes [u8; ecdsa::SIGNATURE_BYTES]),
}

impl MultiSignature<'_> {
    /// Returns the signature's bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8] {
        match *self {
            Self::Ed25519(bytes) | Self::Sr25519(bytes) => bytes,
            Self::Ecdsa(bytes) => bytes,
        }
    }

    /// Returns the signature's scheme.
    #[must_use]
    pub const fn scheme(self) -> SigningScheme {
        match self {
            Self::Ed25519(_) => SigningScheme::Ed25519,
            Self::Sr25519(_) => SigningScheme::Sr25519,
            Self::Ecdsa(_) => SigningScheme::Ecdsa,
        }
    }
}

/// The sender address of a signed extrinsic, a variant of `MultiAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Address<'bytes> {
    /// `MultiAddress::Id`: a 32-byte account id.
    Id(&'bytes [u8; ss58::ACCOUNT_ID_BYTES]),
    /// `MultiAddress::Raw`: a length-prefixed byte sequence.
    Raw(&'bytes [u8]),
}

impl Address<'_> {
    /// Returns the encoded bytes of a `MultiAddress::Raw` carrying `raw_len` bytes: the variant
    /// tag, compact `u32` length prefix, and raw bytes.
    ///
    /// # Errors
    ///
    /// `None` when `raw_len` exceeds `u32::MAX` or the encoded length overflows.
    #[must_use]
    pub fn raw_encoded_len(raw_len: usize) -> Option<usize> {
        let narrow = u32::try_from(raw_len).ok()?;
        let prefix = compact::byte_len(u128::from(narrow));
        1_usize.checked_add(prefix)?.checked_add(raw_len)
    }

    /// Returns the encoded bytes of this `MultiAddress` value including its variant tag.
    ///
    /// # Errors
    ///
    /// `None` when a `Raw` payload exceeds `u32::MAX` or its encoded length overflows.
    #[must_use]
    pub fn encoded_len(self) -> Option<usize> {
        match self {
            Self::Id(_) => Some(extrinsic::ACCOUNT_ID_ADDRESS_BYTES),
            Self::Raw(bytes) => Self::raw_encoded_len(bytes.len()),
        }
    }
}

/// The signer of an extrinsic: its address and signature, each behind its variant tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddressSigner<'bytes> {
    /// The tag of the address's `MultiAddress` variant.
    pub address_tag: u8,
    /// The signer's address.
    pub address: Address<'bytes>,
    /// The tag of the signature's `MultiSignature` variant.
    pub signature_tag: u8,
    /// The signature.
    pub signature: MultiSignature<'bytes>,
}

/// The signer of an extrinsic: its account and signature, each behind its variant tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signer<'bytes> {
    /// The tag of `MultiAddress::Id`.
    pub address_tag: u8,
    /// The signer's account id.
    pub account_id: &'bytes [u8; ss58::ACCOUNT_ID_BYTES],
    /// The tag of the signature's `MultiSignature` variant.
    pub signature_tag: u8,
    /// The signature.
    pub signature: MultiSignature<'bytes>,
}

impl<'bytes> Signer<'bytes> {
    /// Returns this signer with its account id as [`Address::Id`].
    #[must_use]
    pub const fn as_address_signer(&self) -> AddressSigner<'bytes> {
        AddressSigner {
            address_tag: self.address_tag,
            address: Address::Id(self.account_id),
            signature_tag: self.signature_tag,
            signature: self.signature,
        }
    }
}

/// Reasons a signed extrinsic is not written from its parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartsError {
    /// The output is shorter than the extrinsic.
    OutputTooSmall {
        /// Bytes of the extrinsic.
        required: usize,
    },
    /// The extrinsic's length overflows, or exceeds `u32::MAX`.
    TooLarge,
}

/// Reasons an extrinsic whose length is known is not written; nothing is then written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteError {
    /// The output is shorter than the extrinsic.
    OutputTooSmall {
        /// Bytes of the extrinsic.
        required: usize,
    },
}

/// Reasons a bare extrinsic is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BareError {
    /// The call is not a value of the metadata's call type.
    InvalidCall(WalkError),
    /// The extrinsic metadata is unreadable.
    InvalidHeader(QueryError),
    /// The output is shorter than the extrinsic.
    OutputTooSmall {
        /// Bytes of the extrinsic.
        required: usize,
    },
    /// The extrinsic's length exceeds `u32::MAX`.
    TooLarge,
    /// The metadata accepts neither extrinsic version 4 nor 5.
    UnsupportedExtrinsicVersion,
}

/// Reasons a signed extrinsic is not written from a signature and the metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The metadata gives no tag for an account address.
    InvalidAddressTag(TagError),
    /// The call is not a value of the metadata's call type.
    InvalidCall(WalkError),
    /// The metadata gives no tag for the signature's scheme.
    InvalidSignatureTag(TagError),
    /// The extension or implicit values do not fit the metadata.
    InvalidSignedExtensions(SignedExtensionsError),
    /// The output is shorter than the extrinsic.
    OutputTooSmall {
        /// Bytes of the extrinsic.
        required: usize,
    },
    /// The extrinsic's length overflows, or exceeds `u32::MAX`.
    TooLarge,
}

/// The inner length of an extrinsic, which its compact prefix encodes, and its whole length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Lengths {
    /// Bytes after the prefix.
    inner: u32,
    /// Bytes with the prefix.
    output: usize,
}

impl Lengths {
    /// Returns the lengths of a signed extrinsic of `scheme` with a `MultiAddress::Id` address,
    /// `extension_len` bytes of extension values and a `call_len`-byte call, or `None` when they
    /// exceed `u32::MAX`.
    pub(crate) fn signed(
        scheme: SigningScheme,
        extension_len: usize,
        call_len: usize,
    ) -> Option<Self> {
        Self::signed_with_address(
            extrinsic::ACCOUNT_ID_ADDRESS_BYTES,
            scheme,
            extension_len,
            call_len,
        )
    }

    /// Returns the lengths of a signed extrinsic of `scheme` with an `address_len`-byte encoded
    /// `MultiAddress`, `extension_len` bytes of extension values and a `call_len`-byte call, or
    /// `None` when they exceed `u32::MAX`.
    pub(crate) fn signed_with_address(
        address_len: usize,
        scheme: SigningScheme,
        extension_len: usize,
        call_len: usize,
    ) -> Option<Self> {
        let inner = 1_usize
            .checked_add(address_len)?
            .checked_add(scheme.multi_signature_bytes())?
            .checked_add(extension_len)?
            .checked_add(call_len)?;
        Self::of_inner(inner)
    }

    /// Returns the whole length.
    pub(crate) const fn output(self) -> usize {
        self.output
    }

    /// Returns the length after the prefix.
    pub(crate) const fn inner(self) -> u32 {
        self.inner
    }

    /// Returns the lengths of an extrinsic of `inner` bytes after its prefix.
    fn of_inner(inner: usize) -> Option<Self> {
        let narrow = u32::try_from(inner).ok()?;
        let prefix = compact::byte_len(u128::from(narrow));
        Some(Self { inner: narrow, output: prefix.checked_add(inner)? })
    }
}

/// Returns the bytes of a signed extrinsic of `scheme` with a `MultiAddress::Id` address,
/// `extension_len` bytes of extension values and a `call_len`-byte call.
///
/// # Errors
///
/// `None` when the length overflows or the inner length exceeds `u32::MAX`.
#[must_use]
pub fn encoded_len(scheme: SigningScheme, extension_len: usize, call_len: usize) -> Option<usize> {
    Lengths::signed(scheme, extension_len, call_len).map(Lengths::output)
}

/// Returns the bytes of a signed extrinsic carrying `address` and a `scheme` signature with
/// `extension_len` bytes of extension values and a `call_len`-byte call.
///
/// # Errors
///
/// `None` when the length overflows or the inner length exceeds `u32::MAX`.
#[must_use]
pub fn encoded_len_with_address(
    address: Address<'_>,
    scheme: SigningScheme,
    extension_len: usize,
    call_len: usize,
) -> Option<usize> {
    let address_len = address.encoded_len()?;
    Lengths::signed_with_address(address_len, scheme, extension_len, call_len).map(Lengths::output)
}

/// Returns the bytes of a signed extrinsic carrying a `MultiAddress::Raw` payload of `raw_len`
/// bytes and a `scheme` signature with `extension_len` bytes of extension values and a
/// `call_len`-byte call.
///
/// # Errors
///
/// `None` when `raw_len` or the inner length exceeds `u32::MAX`, or any sum overflows.
#[must_use]
pub fn encoded_len_with_raw_address(
    raw_len: usize,
    scheme: SigningScheme,
    extension_len: usize,
    call_len: usize,
) -> Option<usize> {
    let address_len = Address::raw_encoded_len(raw_len)?;
    Lengths::signed_with_address(address_len, scheme, extension_len, call_len).map(Lengths::output)
}

/// Writes the signed extrinsic of `signer` with the extension values `extension` and the call
/// `call` to `output`, and returns its length.
pub fn write_parts(
    signer: &Signer<'_>,
    extension: &[u8],
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, PartsError> {
    write_address_parts(&signer.as_address_signer(), extension, call, output)
}

/// Writes the signed extrinsic of `signer` (supporting both `MultiAddress::Id` and
/// `MultiAddress::Raw`) with the extension values `extension` and the call `call` to `output`,
/// and returns its length.
pub fn write_address_parts(
    signer: &AddressSigner<'_>,
    extension: &[u8],
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, PartsError> {
    let address_len = signer.address.encoded_len().ok_or(PartsError::TooLarge)?;
    let lengths = Lengths::signed_with_address(
        address_len,
        signer.signature.scheme(),
        extension.len(),
        call.len(),
    )
    .ok_or(PartsError::TooLarge)?;
    write_address(lengths, signer, extension, call, output)
        .map_err(|WriteError::OutputTooSmall { required }| PartsError::OutputTooSmall { required })
}

/// Writes the bare extrinsic of `call` to `output` in version 4 if the metadata accepts it, else
/// version 5, once the call is a value of the call type. Returns its length.
pub fn write_bare(
    metadata: &Metadata<'_>,
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, BareError> {
    write_bare_in_view(&metadata.view(), call, output)
}

/// Writes the bare extrinsic of `call` against a borrowed [`MetadataView`].
pub fn write_bare_in_view(
    metadata: &MetadataView<'_, '_>,
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, BareError> {
    walk::validate(metadata, metadata.call_ty(), call).map_err(BareError::InvalidCall)?;
    let versions =
        metadata.extrinsic_header().map_err(BareError::InvalidHeader)?.supported_versions;
    let version = if message::supports_version(versions, message::SIGNED_VERSION) {
        message::SIGNED_VERSION
    } else if message::supports_version(versions, BARE_VERSION_5) {
        BARE_VERSION_5
    } else {
        return Err(BareError::UnsupportedExtrinsicVersion);
    };
    let inner = call.len().checked_add(1).ok_or(BareError::TooLarge)?;
    let lengths = Lengths::of_inner(inner).ok_or(BareError::TooLarge)?;
    write_extrinsic(lengths, &[slice::from_ref(&version), call], output)
        .map_err(|WriteError::OutputTooSmall { required }| BareError::OutputTooSmall { required })
}

/// Writes the signed extrinsic of `payload` with `account_id` and `signature` to `output` once
/// the call is a value of the call type and the extension values fit the metadata, and returns
/// its length.
pub fn encode(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    account_id: &[u8; ss58::ACCOUNT_ID_BYTES],
    signature: MultiSignature<'_>,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    encode_address_in_view(&metadata.view(), payload, Address::Id(account_id), signature, output)
}

/// Writes a signed extrinsic using a borrowed [`MetadataView`] without rebuilding [`Metadata`].
pub fn encode_in_view(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    account_id: &[u8; ss58::ACCOUNT_ID_BYTES],
    signature: MultiSignature<'_>,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    encode_address_in_view(metadata, payload, Address::Id(account_id), signature, output)
}

/// Writes the signed extrinsic of `payload` with `address` and `signature` to `output`, and
/// returns its length.
///
/// Validates the call against the metadata call type and the extension values against the
/// metadata extensions before writing. Supports both `MultiAddress::Id` and `MultiAddress::Raw`.
pub fn encode_address(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    address: Address<'_>,
    signature: MultiSignature<'_>,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    encode_address_in_view(&metadata.view(), payload, address, signature, output)
}

/// Writes a signed extrinsic with `address` using a borrowed [`MetadataView`].
pub fn encode_address_in_view(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    address: Address<'_>,
    signature: MultiSignature<'_>,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let signature_tag = encoding::signature_tag_in_view(metadata, signature.scheme())
        .map_err(EncodeError::InvalidSignatureTag)?;
    walk::validate(metadata, metadata.call_ty(), payload.call).map_err(EncodeError::InvalidCall)?;
    let signed = SignedExtensions::validate_in_view(metadata, payload.extension, payload.implicit)
        .map_err(EncodeError::InvalidSignedExtensions)?;
    let address_tag = match address {
        Address::Id(_) => {
            encoding::address_tag_in_view(metadata).map_err(EncodeError::InvalidAddressTag)?
        }
        Address::Raw(_) => encoding::raw_address_tag_in_view(metadata)
            .map_err(EncodeError::InvalidAddressTag)?
            .ok_or(EncodeError::InvalidAddressTag(TagError::InvalidVariant(
                VariantError::MissingVariant,
            )))?,
    };
    let signer = AddressSigner { address_tag, address, signature_tag, signature };
    let address_len = address.encoded_len().ok_or(EncodeError::TooLarge)?;
    let lengths = Lengths::signed_with_address(
        address_len,
        signature.scheme(),
        signed.extension().len(),
        payload.call.len(),
    )
    .ok_or(EncodeError::TooLarge)?;
    write_address(lengths, &signer, signed.extension(), payload.call, output)
        .map_err(|WriteError::OutputTooSmall { required }| EncodeError::OutputTooSmall { required })
}

/// Encodes the optional compact length prefix and payload slice of `address` after its tag byte.
pub(crate) fn address_parts<'bytes, 'prefix>(
    address: Address<'bytes>,
    prefix_buffer: &'prefix mut [u8; MAX_COMPACT_U32_BYTES],
) -> Option<(&'prefix [u8], &'bytes [u8])> {
    match address {
        Address::Id(account_id) => Some((&[], account_id)),
        Address::Raw(raw) => {
            let narrow = u32::try_from(raw.len()).ok()?;
            let prefix_len = compact::encode_into(u128::from(narrow), prefix_buffer).ok()?;
            Some((prefix_buffer.get(..prefix_len)?, raw))
        }
    }
}

/// Writes a signed extrinsic of `lengths` to `output`, and returns its length.
pub(crate) fn write(
    lengths: Lengths,
    signer: &Signer<'_>,
    extension: &[u8],
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, WriteError> {
    write_address(lengths, &signer.as_address_signer(), extension, call, output)
}

/// Writes a signed extrinsic carrying `Address::Id` or `Address::Raw` of `lengths` to `output`,
/// and returns its length.
pub(crate) fn write_address(
    lengths: Lengths,
    signer: &AddressSigner<'_>,
    extension: &[u8],
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, WriteError> {
    let mut compact_prefix = [0_u8; MAX_COMPACT_U32_BYTES];
    let Some((address_prefix, address_bytes)) = address_parts(signer.address, &mut compact_prefix)
    else {
        return Err(WriteError::OutputTooSmall { required: lengths.output });
    };
    let parts = [
        slice::from_ref(&SIGNED_VERSION_BYTE),
        slice::from_ref(&signer.address_tag),
        address_prefix,
        address_bytes,
        slice::from_ref(&signer.signature_tag),
        signer.signature.bytes(),
        extension,
        call,
    ];
    write_extrinsic(lengths, &parts, output)
}

/// Writes to `output` the compact inner length of `lengths` and then `parts`, which are that
/// long, and returns the whole length.
fn write_extrinsic(
    lengths: Lengths,
    parts: &[&[u8]],
    output: &mut [u8],
) -> Result<usize, WriteError> {
    let too_small = WriteError::OutputTooSmall { required: lengths.output };
    if output.len() < lengths.output {
        return Err(too_small);
    }
    let Ok(prefix_len) = compact::encode_into(u128::from(lengths.inner), output) else {
        return Err(too_small);
    };
    let Some(rest) = output.get_mut(prefix_len..) else { return Err(too_small) };
    if extrinsic::concatenate(parts, rest).is_none() {
        return Err(too_small);
    }
    Ok(lengths.output)
}
