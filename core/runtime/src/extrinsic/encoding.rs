//! The variant tags with which a runtime encodes the address and signature of a signed
//! extrinsic, read from its `MultiAddress` and `MultiSignature` types, and the genesis hash a
//! transaction proof commits to.

use metadata::decode::QueryError;
use metadata::decode::open::{Metadata, MetadataView};
use metadata::depth;
use metadata::proof::ProofError;
use metadata::proof::parts::Parts;
use metadata::registry::wire::ViewError;
use metadata::registry::{Primitive, TypeDef, TypeId};
use metadata::schema::{self, SchemaError};
use metadata::value::Resolver;

use crate::extrinsic::{self, SigningScheme};

/// The second path segment of `MultiAddress`.
const MULTIADDRESS: &[u8] = b"multiaddress";

/// The last path segment of `MultiAddress`.
const MULTI_ADDRESS: &[u8] = b"MultiAddress";

/// The last path segment of `MultiSignature`.
const MULTI_SIGNATURE: &[u8] = b"MultiSignature";

/// The `MultiAddress` variant of an account id.
const ID: &[u8] = b"Id";

/// The `MultiAddress` variant of a raw byte sequence.
const RAW: &[u8] = b"Raw";

/// The identifier of the extension whose implicit value is the genesis hash.
const CHECK_GENESIS: &[u8] = b"CheckGenesis";

/// Bytes of an account id, as an array length of the registry.
const ACCOUNT_ID_BYTES: u32 = 32;

/// Bytes of an Ed25519 signature, as an array length of the registry.
const ED25519_SIGNATURE_BYTES: u32 = 64;

/// Bytes of an sr25519 signature, as an array length of the registry.
const SR25519_SIGNATURE_BYTES: u32 = 64;

/// Bytes of an ECDSA signature, as an array length of the registry.
const ECDSA_SIGNATURE_BYTES: u32 = 65;

/// Bytes of a genesis hash.
const GENESIS_HASH_BYTES: usize = 32;

/// The variant tags of an account address and of each signature scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedEncoding {
    /// The tag of `MultiAddress::Id`.
    pub address: u8,
    /// The tag of `MultiSignature::Ed25519`.
    pub ed25519: u8,
    /// The tag of `MultiSignature::Sr25519`.
    pub sr25519: u8,
    /// The tag of `MultiSignature::Ecdsa`.
    pub ecdsa: u8,
}

impl SignedEncoding {
    /// Returns the tag of `scheme`'s signature.
    #[must_use]
    pub const fn signature_tag(self, scheme: SigningScheme) -> u8 {
        match scheme {
            SigningScheme::Ed25519 => self.ed25519,
            SigningScheme::Sr25519 => self.sr25519,
            SigningScheme::Ecdsa => self.ecdsa,
        }
    }
}

/// Reasons a variant of an address or signature type gives no tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariantError {
    /// A type inside the variant does not have the shape of a newtype or a byte array.
    InvalidField(SchemaError),
    /// A type is unknown or unreadable.
    InvalidType(QueryError),
    /// A variant or field list is unreadable.
    InvalidVariant(ViewError),
    /// The type is no enum, or the variant has not one unnamed field.
    MetadataMismatch,
    /// The enum has no variant of the name.
    MissingVariant,
    /// The newtypes around the bytes nest deeper than the limit.
    NestingTooDeep,
}

/// Reasons the address and signature types give no [`SignedEncoding`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingError {
    /// A type is not `sp_runtime::multiaddress::MultiAddress` or `sp_runtime::MultiSignature`.
    InvalidPath(SchemaError),
    /// A variant gives no tag.
    InvalidVariant(VariantError),
}

/// Reasons the metadata gives no tag for an extrinsic's address or signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagError {
    /// The extrinsic metadata is unreadable.
    InvalidHeader(QueryError),
    /// The variant gives no tag.
    InvalidVariant(VariantError),
}

/// Reasons a transaction proof gives no genesis hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenesisError {
    /// The proof's extensions are unreadable.
    InvalidProof(ProofError),
    /// `CheckGenesis` does not carry nothing explicit and an `H256` implicit.
    InvalidType(SchemaError),
    /// The values are not empty and 32 bytes.
    MetadataMismatch,
    /// The proof has no `CheckGenesis` extension.
    MissingExtension,
}

/// Returns the tags of `MultiAddress::Id` in `address_type` and of each `MultiSignature`
/// variant in `signature_type`, once the types have those paths.
pub fn signed<'bytes, R: Resolver<'bytes>>(
    resolver: &R,
    address_type: TypeId,
    signature_type: TypeId,
) -> Result<SignedEncoding, EncodingError> {
    signed_dyn(resolver, address_type, signature_type)
}

/// Non-generic body of [`signed`] sharing one compiled copy across all resolvers.
fn signed_dyn(
    resolver: &dyn Resolver<'_>,
    address_type: TypeId,
    signature_type: TypeId,
) -> Result<SignedEncoding, EncodingError> {
    schema::require_path(
        resolver,
        address_type,
        &[extrinsic::SP_RUNTIME, MULTIADDRESS, MULTI_ADDRESS],
    )
    .map_err(EncodingError::InvalidPath)?;
    schema::require_path(resolver, signature_type, &[extrinsic::SP_RUNTIME, MULTI_SIGNATURE])
        .map_err(EncodingError::InvalidPath)?;
    Ok(SignedEncoding {
        address: tag(resolver, address_type, None)?,
        ed25519: tag(resolver, signature_type, Some(SigningScheme::Ed25519))?,
        sr25519: tag(resolver, signature_type, Some(SigningScheme::Sr25519))?,
        ecdsa: tag(resolver, signature_type, Some(SigningScheme::Ecdsa))?,
    })
}

/// Returns the tag of the address variant, for `None`, or of `scheme`'s, in `type_id`.
fn tag(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    scheme: Option<SigningScheme>,
) -> Result<u8, EncodingError> {
    let (name, len) = variant_of(scheme);
    signed_variant(resolver, type_id, name, len).map_err(EncodingError::InvalidVariant)
}

/// Returns the tag of `MultiAddress::Raw(Vec<u8>)` in `address_type`, once the type has the
/// `MultiAddress` path, or `None` when it declares no `Raw` variant.
pub fn raw_address_tag_of<'bytes, R: Resolver<'bytes>>(
    resolver: &R,
    address_type: TypeId,
) -> Result<Option<u8>, EncodingError> {
    raw_address_tag_dyn(resolver, address_type)
}

/// Non-generic body of [`raw_address_tag_of`] sharing one compiled copy across all resolvers.
fn raw_address_tag_dyn(
    resolver: &dyn Resolver<'_>,
    address_type: TypeId,
) -> Result<Option<u8>, EncodingError> {
    schema::require_path(
        resolver,
        address_type,
        &[extrinsic::SP_RUNTIME, MULTIADDRESS, MULTI_ADDRESS],
    )
    .map_err(EncodingError::InvalidPath)?;
    raw_address_variant(resolver, address_type).map_err(EncodingError::InvalidVariant)
}

/// Returns the tag of `MultiAddress::Id` in the metadata's extrinsic address type.
pub fn address_tag(metadata: &Metadata<'_>) -> Result<u8, TagError> {
    address_tag_in_view(&metadata.view())
}

/// Returns the tag of `MultiAddress::Id` using a borrowed [`MetadataView`].
pub fn address_tag_in_view(metadata: &MetadataView<'_, '_>) -> Result<u8, TagError> {
    let header = metadata.extrinsic_header().map_err(TagError::InvalidHeader)?;
    schema::require_path(
        metadata,
        header.address_ty,
        &[extrinsic::SP_RUNTIME, MULTIADDRESS, MULTI_ADDRESS],
    )
    .map_err(|failure| TagError::InvalidVariant(VariantError::InvalidField(failure)))?;
    let (name, len) = variant_of(None);
    signed_variant(metadata, header.address_ty, name, len).map_err(TagError::InvalidVariant)
}

/// Returns the tag of `MultiAddress::Raw(Vec<u8>)` in the metadata's extrinsic address type, or
/// `None` when it declares no `Raw` variant.
pub fn raw_address_tag(metadata: &Metadata<'_>) -> Result<Option<u8>, TagError> {
    raw_address_tag_in_view(&metadata.view())
}

/// Returns the tag of `MultiAddress::Raw(Vec<u8>)` using a borrowed [`MetadataView`], or `None`
/// when it declares no `Raw` variant.
pub fn raw_address_tag_in_view(metadata: &MetadataView<'_, '_>) -> Result<Option<u8>, TagError> {
    let header = metadata.extrinsic_header().map_err(TagError::InvalidHeader)?;
    schema::require_path(
        metadata,
        header.address_ty,
        &[extrinsic::SP_RUNTIME, MULTIADDRESS, MULTI_ADDRESS],
    )
    .map_err(|failure| TagError::InvalidVariant(VariantError::InvalidField(failure)))?;
    raw_address_variant(metadata, header.address_ty).map_err(TagError::InvalidVariant)
}

/// Returns the tag of `scheme`'s variant in the metadata's extrinsic signature type.
pub fn signature_tag(metadata: &Metadata<'_>, scheme: SigningScheme) -> Result<u8, TagError> {
    signature_tag_in_view(&metadata.view(), scheme)
}

/// Returns the tag of `scheme`'s variant using a borrowed [`MetadataView`].
pub fn signature_tag_in_view(
    metadata: &MetadataView<'_, '_>,
    scheme: SigningScheme,
) -> Result<u8, TagError> {
    let header = metadata.extrinsic_header().map_err(TagError::InvalidHeader)?;
    schema::require_path(metadata, header.signature_ty, &[extrinsic::SP_RUNTIME, MULTI_SIGNATURE])
        .map_err(|failure| TagError::InvalidVariant(VariantError::InvalidField(failure)))?;
    let (name, len) = variant_of(Some(scheme));
    signed_variant(metadata, header.signature_ty, name, len).map_err(TagError::InvalidVariant)
}

/// Returns the genesis hash a transaction proof commits to: the implicit value of its
/// `CheckGenesis` extension, which carries nothing explicit.
pub fn genesis_hash(parts: &Parts<'_>) -> Result<[u8; GENESIS_HASH_BYTES], GenesisError> {
    let extension = parts
        .extension_by_identifier(CHECK_GENESIS)
        .map_err(GenesisError::InvalidProof)?
        .ok_or(GenesisError::MissingExtension)?;
    schema::require_void(parts.view(), extension.explicit_type_id)
        .map_err(GenesisError::InvalidType)?;
    schema::require_h256(parts.view(), extension.implicit_type_id)
        .map_err(GenesisError::InvalidType)?;
    let Ok(hash) = <[u8; GENESIS_HASH_BYTES]>::try_from(extension.implicit) else {
        return Err(GenesisError::MetadataMismatch);
    };
    if !extension.explicit.is_empty() {
        return Err(GenesisError::MetadataMismatch);
    }
    Ok(hash)
}

/// Returns the variant name and byte length of an account address, for `None`, or of the
/// signature of a scheme.
const fn variant_of(scheme: Option<SigningScheme>) -> (&'static [u8], u32) {
    match scheme {
        None => (ID, ACCOUNT_ID_BYTES),
        Some(SigningScheme::Ed25519) => (b"Ed25519", ED25519_SIGNATURE_BYTES),
        Some(SigningScheme::Sr25519) => (b"Sr25519", SR25519_SIGNATURE_BYTES),
        Some(SigningScheme::Ecdsa) => (b"Ecdsa", ECDSA_SIGNATURE_BYTES),
    }
}

/// Returns the tag of the variant `name` of the enum `type_id`, once it has one unnamed field
/// that is, within newtypes, an array of `expected_len` bytes.
fn signed_variant(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    name: &[u8],
    expected_len: u32,
) -> Result<u8, VariantError> {
    let TypeDef::Variant(variants) =
        resolver.portable_type(type_id).map_err(VariantError::InvalidType)?.type_def
    else {
        return Err(VariantError::MetadataMismatch);
    };
    for variant in variants.iter() {
        let variant = variant.map_err(VariantError::InvalidVariant)?;
        if variant.name != name {
            continue;
        }
        if variant.fields.len() != 1 {
            return Err(VariantError::MetadataMismatch);
        }
        let mut fields = variant.fields.iter();
        let field = fields
            .next()
            .ok_or(VariantError::MetadataMismatch)?
            .map_err(VariantError::InvalidVariant)?;
        if fields.next().is_some() || field.name.is_some() {
            return Err(VariantError::MetadataMismatch);
        }
        let mut current = field.ty;
        for _ in 0..=depth::MAX_TYPE_NESTING {
            match resolver.portable_type(current).map_err(VariantError::InvalidType)?.type_def {
                TypeDef::Composite(_) => {
                    current = schema::require_single_unnamed_field(resolver, current)
                        .map_err(VariantError::InvalidField)?;
                }
                TypeDef::Array { len: _, ty: _ } => {
                    schema::require_byte_array(resolver, current, expected_len)
                        .map_err(VariantError::InvalidField)?;
                    return Ok(variant.index);
                }
                TypeDef::Variant(_)
                | TypeDef::Sequence(_)
                | TypeDef::Tuple(_)
                | TypeDef::Primitive(_)
                | TypeDef::Compact(_)
                | TypeDef::BitSequence(_) => return Err(VariantError::MetadataMismatch),
            }
        }
        return Err(VariantError::NestingTooDeep);
    }
    Err(VariantError::MissingVariant)
}

/// Returns the tag of the `Raw` variant of the enum `type_id`, once it has one unnamed field
/// that is, within newtypes, a sequence of `u8`, or `None` when no variant is named `Raw`.
fn raw_address_variant(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
) -> Result<Option<u8>, VariantError> {
    let TypeDef::Variant(variants) =
        resolver.portable_type(type_id).map_err(VariantError::InvalidType)?.type_def
    else {
        return Err(VariantError::MetadataMismatch);
    };
    for variant in variants.iter() {
        let variant = variant.map_err(VariantError::InvalidVariant)?;
        if variant.name != RAW {
            continue;
        }
        if variant.fields.len() != 1 {
            return Err(VariantError::MetadataMismatch);
        }
        let mut fields = variant.fields.iter();
        let field = fields
            .next()
            .ok_or(VariantError::MetadataMismatch)?
            .map_err(VariantError::InvalidVariant)?;
        if fields.next().is_some() || field.name.is_some() {
            return Err(VariantError::MetadataMismatch);
        }
        let mut current = field.ty;
        for _ in 0..=depth::MAX_TYPE_NESTING {
            match resolver.portable_type(current).map_err(VariantError::InvalidType)?.type_def {
                TypeDef::Composite(_) => {
                    current = schema::require_single_unnamed_field(resolver, current)
                        .map_err(VariantError::InvalidField)?;
                }
                TypeDef::Sequence(element) => {
                    schema::require_primitive(resolver, element, Primitive::U8)
                        .map_err(VariantError::InvalidField)?;
                    return Ok(Some(variant.index));
                }
                TypeDef::Variant(_)
                | TypeDef::Array { len: _, ty: _ }
                | TypeDef::Tuple(_)
                | TypeDef::Primitive(_)
                | TypeDef::Compact(_)
                | TypeDef::BitSequence(_) => return Err(VariantError::MetadataMismatch),
            }
        }
        return Err(VariantError::NestingTooDeep);
    }
    Ok(None)
}
