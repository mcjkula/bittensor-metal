//! The variant tags with which a runtime encodes the address and signature of a signed
//! extrinsic, read from its `MultiAddress` and `MultiSignature` types, and the genesis hash a
//! transaction proof commits to.

use core::error::Error;
use core::fmt;

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::decode::open::{Metadata, MetadataView};
use bittensor_metadata::depth;
use bittensor_metadata::proof::ProofError;
use bittensor_metadata::proof::parts::Parts;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::schema::{self, SchemaError};
use bittensor_metadata::value::Resolver;

use crate::extrinsic::{self, SigningScheme};

/// The second path segment of `MultiAddress`.
const MULTIADDRESS: &[u8] = b"multiaddress";

/// The last path segment of `MultiAddress`.
const MULTI_ADDRESS: &[u8] = b"MultiAddress";

/// The last path segment of `MultiSignature`.
const MULTI_SIGNATURE: &[u8] = b"MultiSignature";

/// The first path segment of Subtensor's `SubtensorSignature`.
const SUBTENSOR_RUNTIME_COMMON: &[u8] = b"subtensor_runtime_common";

/// The second path segment of Subtensor's `SubtensorSignature`.
const PQ_SIGNATURE: &[u8] = b"pq_signature";

/// The last path segment of Subtensor's `SubtensorSignature`.
const SUBTENSOR_SIGNATURE: &[u8] = b"SubtensorSignature";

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

impl From<SchemaError> for VariantError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: SchemaError) -> Self {
        Self::InvalidField(source)
    }
}

impl From<QueryError> for VariantError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: QueryError) -> Self {
        Self::InvalidType(source)
    }
}

impl From<ViewError> for VariantError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: ViewError) -> Self {
        Self::InvalidVariant(source)
    }
}

impl fmt::Display for VariantError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidField(_) => "address or signature variant field shape is invalid",
            Self::InvalidType(_) => "address or signature type is unreadable",
            Self::InvalidVariant(_) => "address or signature variant list is unreadable",
            Self::MetadataMismatch => {
                "address or signature metadata does not match expected enum shape"
            }
            Self::MissingVariant => "address or signature enum is missing the required variant",
            Self::NestingTooDeep => "address or signature newtype nesting exceeds the limit",
        })
    }
}

impl Error for VariantError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidField(source) => Some(source),
            Self::InvalidType(source) => Some(source),
            Self::InvalidVariant(source) => Some(source),
            Self::MetadataMismatch | Self::MissingVariant | Self::NestingTooDeep => None,
        }
    }
}

/// Reasons the address and signature types give no [`SignedEncoding`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingError {
    /// A type is not `sp_runtime::multiaddress::MultiAddress` or a supported signature enum
    /// (`sp_runtime::MultiSignature` or `subtensor_runtime_common::pq_signature::SubtensorSignature`).
    InvalidPath(SchemaError),
    /// A variant gives no tag.
    InvalidVariant(VariantError),
}

impl From<SchemaError> for EncodingError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: SchemaError) -> Self {
        Self::InvalidPath(source)
    }
}

impl From<VariantError> for EncodingError {
    // laws: unverified -- wraps variant error containing foreign bittensor_metadata types
    fn from(source: VariantError) -> Self {
        Self::InvalidVariant(source)
    }
}

impl fmt::Display for EncodingError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidPath(_) => "extrinsic address or signature type path is invalid",
            Self::InvalidVariant(_) => "extrinsic address or signature variant gives no tag",
        })
    }
}

impl Error for EncodingError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPath(source) => Some(source),
            Self::InvalidVariant(source) => Some(source),
        }
    }
}

/// Reasons the metadata gives no tag for an extrinsic's address or signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagError {
    /// The extrinsic metadata is unreadable.
    InvalidHeader(QueryError),
    /// The variant gives no tag.
    InvalidVariant(VariantError),
}

impl From<QueryError> for TagError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: QueryError) -> Self {
        Self::InvalidHeader(source)
    }
}

impl From<VariantError> for TagError {
    // laws: unverified -- wraps variant error containing foreign bittensor_metadata types
    fn from(source: VariantError) -> Self {
        Self::InvalidVariant(source)
    }
}

impl fmt::Display for TagError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidHeader(_) => "extrinsic metadata header is unreadable",
            Self::InvalidVariant(_) => "extrinsic address or signature variant gives no tag",
        })
    }
}

impl Error for TagError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidHeader(source) => Some(source),
            Self::InvalidVariant(source) => Some(source),
        }
    }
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

impl From<ProofError> for GenesisError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: ProofError) -> Self {
        Self::InvalidProof(source)
    }
}

impl From<SchemaError> for GenesisError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: SchemaError) -> Self {
        Self::InvalidType(source)
    }
}

impl fmt::Display for GenesisError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidProof(_) => "transaction proof extensions are unreadable",
            Self::InvalidType(_) => "CheckGenesis extension types do not match expected schema",
            Self::MetadataMismatch => {
                "CheckGenesis extension explicit or implicit value length is invalid"
            }
            Self::MissingExtension => "transaction proof has no CheckGenesis extension",
        })
    }
}

impl Error for GenesisError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidProof(source) => Some(source),
            Self::InvalidType(source) => Some(source),
            Self::MetadataMismatch | Self::MissingExtension => None,
        }
    }
}

// laws: unverified -- inspects foreign Resolver metadata types with generic parameter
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
    )?;
    require_signature_path(resolver, signature_type)?;
    Ok(SignedEncoding {
        address: tag(resolver, address_type, None)?,
        ed25519: tag(resolver, signature_type, Some(SigningScheme::Ed25519))?,
        sr25519: tag(resolver, signature_type, Some(SigningScheme::Sr25519))?,
        ecdsa: tag(resolver, signature_type, Some(SigningScheme::Ecdsa))?,
    })
}

/// Verifies that `signature_type` is `sp_runtime::MultiSignature` or
/// `subtensor_runtime_common::pq_signature::SubtensorSignature`.
fn require_signature_path(
    resolver: &dyn Resolver<'_>,
    signature_type: TypeId,
) -> Result<(), SchemaError> {
    let path = resolver.type_path(signature_type).map_err(|failure| match failure {
        QueryError::UnknownType => SchemaError::UnknownType,
        QueryError::Malformed => SchemaError::Malformed,
    })?;
    if schema::path_equals(&path, &[extrinsic::SP_RUNTIME, MULTI_SIGNATURE])?
        || schema::path_equals(
            &path,
            &[SUBTENSOR_RUNTIME_COMMON, PQ_SIGNATURE, SUBTENSOR_SIGNATURE],
        )?
    {
        return Ok(());
    }
    Err(SchemaError::MetadataMismatch)
}

/// Returns the tag of the address variant, for `None`, or of `scheme`'s, in `type_id`.
fn tag(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    scheme: Option<SigningScheme>,
) -> Result<u8, EncodingError> {
    let (name, len) = variant_of(scheme);
    Ok(signed_variant(resolver, type_id, name, len)?)
}

// laws: unverified -- inspects foreign Resolver metadata types with generic parameter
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
    )?;
    Ok(variant_tag(resolver, address_type, RAW, FieldShape::ByteSequence)?)
}

// laws: unverified -- reads extrinsic variant tags through foreign metadata handle
/// Returns the tag of `MultiAddress::Id` in the metadata's extrinsic address type.
pub fn address_tag(metadata: &Metadata<'_>) -> Result<u8, TagError> {
    address_tag_in_view(&metadata.view())
}

// laws: unverified -- reads extrinsic variant tags through foreign metadata handle
/// Returns the tag of `MultiAddress::Id` using a borrowed [`MetadataView`].
pub fn address_tag_in_view(metadata: &MetadataView<'_, '_>) -> Result<u8, TagError> {
    let header = metadata.extrinsic_header()?;
    schema::require_path(
        metadata,
        header.address_ty,
        &[extrinsic::SP_RUNTIME, MULTIADDRESS, MULTI_ADDRESS],
    )
    .map_err(|failure| TagError::InvalidVariant(VariantError::InvalidField(failure)))?;
    let (name, len) = variant_of(None);
    Ok(signed_variant(metadata, header.address_ty, name, len)?)
}

// laws: unverified -- reads extrinsic variant tags through foreign metadata handle
/// Returns the tag of `MultiAddress::Raw(Vec<u8>)` in the metadata's extrinsic address type, or
/// `None` when it declares no `Raw` variant.
pub fn raw_address_tag(metadata: &Metadata<'_>) -> Result<Option<u8>, TagError> {
    raw_address_tag_in_view(&metadata.view())
}

// laws: unverified -- reads extrinsic variant tags through foreign metadata handle
/// Returns the tag of `MultiAddress::Raw(Vec<u8>)` using a borrowed [`MetadataView`], or `None`
/// when it declares no `Raw` variant.
pub fn raw_address_tag_in_view(metadata: &MetadataView<'_, '_>) -> Result<Option<u8>, TagError> {
    let header = metadata.extrinsic_header()?;
    schema::require_path(
        metadata,
        header.address_ty,
        &[extrinsic::SP_RUNTIME, MULTIADDRESS, MULTI_ADDRESS],
    )
    .map_err(|failure| TagError::InvalidVariant(VariantError::InvalidField(failure)))?;
    Ok(variant_tag(metadata, header.address_ty, RAW, FieldShape::ByteSequence)?)
}

// laws: unverified -- reads extrinsic variant tags through foreign metadata handle
/// Returns the tag of `scheme`'s variant in the metadata's extrinsic signature type.
pub fn signature_tag(metadata: &Metadata<'_>, scheme: SigningScheme) -> Result<u8, TagError> {
    signature_tag_in_view(&metadata.view(), scheme)
}

// laws: unverified -- reads extrinsic variant tags through foreign metadata handle
/// Returns the tag of `scheme`'s variant using a borrowed [`MetadataView`].
pub fn signature_tag_in_view(
    metadata: &MetadataView<'_, '_>,
    scheme: SigningScheme,
) -> Result<u8, TagError> {
    let header = metadata.extrinsic_header()?;
    require_signature_path(metadata, header.signature_ty)
        .map_err(|failure| TagError::InvalidVariant(VariantError::InvalidField(failure)))?;
    let (name, len) = variant_of(Some(scheme));
    Ok(signed_variant(metadata, header.signature_ty, name, len)?)
}

// laws: unverified -- reads CheckGenesis implicit hash from foreign proof parts
/// Returns the genesis hash a transaction proof commits to: the implicit value of its
/// `CheckGenesis` extension, which carries nothing explicit.
pub fn genesis_hash(parts: &Parts<'_>) -> Result<[u8; GENESIS_HASH_BYTES], GenesisError> {
    let extension =
        parts.extension_by_identifier(CHECK_GENESIS)?.ok_or(GenesisError::MissingExtension)?;
    schema::require_void(parts.view(), extension.explicit_type_id)?;
    schema::require_h256(parts.view(), extension.implicit_type_id)?;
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

/// The byte shape expected inside a single-field address or signature enum variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldShape {
    /// A fixed-size byte array `[u8; len]`.
    ByteArray(u32),
    /// A byte sequence `Vec<u8>`.
    ByteSequence,
}

/// Returns the tag of the variant `name` of the enum `type_id`, once it has one unnamed field
/// that is, within newtypes, an array of `expected_len` bytes.
fn signed_variant(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    name: &[u8],
    expected_len: u32,
) -> Result<u8, VariantError> {
    variant_tag(resolver, type_id, name, FieldShape::ByteArray(expected_len))?
        .ok_or(VariantError::MissingVariant)
}

/// Returns the tag of the variant `name` of the enum `type_id`, once it has one unnamed field
/// that matches `shape` within newtypes, or `None` when no variant is named `name`.
fn variant_tag(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    name: &[u8],
    shape: FieldShape,
) -> Result<Option<u8>, VariantError> {
    let TypeDef::Variant(variants) = resolver.portable_type(type_id)?.type_def else {
        return Err(VariantError::MetadataMismatch);
    };
    for variant in variants.iter() {
        let variant = variant?;
        if variant.name != name {
            continue;
        }
        if variant.fields.len() != 1 {
            return Err(VariantError::MetadataMismatch);
        }
        let mut fields = variant.fields.iter();
        let field = fields.next().ok_or(VariantError::MetadataMismatch)??;
        if fields.next().is_some() || field.name.is_some() {
            return Err(VariantError::MetadataMismatch);
        }
        let mut current = field.ty;
        for _ in 0..=depth::MAX_TYPE_NESTING {
            let def = resolver.portable_type(current)?.type_def;
            match (def, shape) {
                (TypeDef::Composite(_), _) => {
                    current = schema::require_single_unnamed_field(resolver, current)?;
                }
                (TypeDef::Array { len: _, ty: _ }, FieldShape::ByteArray(expected_len)) => {
                    schema::require_byte_array(resolver, current, expected_len)?;
                    return Ok(Some(variant.index));
                }
                (TypeDef::Sequence(element), FieldShape::ByteSequence) => {
                    schema::require_primitive(resolver, element, Primitive::U8)?;
                    return Ok(Some(variant.index));
                }
                (
                    TypeDef::Variant(_)
                    | TypeDef::Sequence(_)
                    | TypeDef::Array { len: _, ty: _ }
                    | TypeDef::Tuple(_)
                    | TypeDef::Primitive(_)
                    | TypeDef::Compact(_)
                    | TypeDef::BitSequence(_),
                    _,
                ) => return Err(VariantError::MetadataMismatch),
            }
        }
        return Err(VariantError::NestingTooDeep);
    }
    Ok(None)
}
