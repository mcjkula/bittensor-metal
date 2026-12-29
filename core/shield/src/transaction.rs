//! A Shield transaction: an inner signed extrinsic sealed to `MevShield::NextKey`, carried by
//! the `MevShield::submit_encrypted` call of an outer transaction.
//!
//! The outer transaction's proof is the inner transaction's, with the outer extension values.
//! Its mortal header's state proves the next key and the block it expires at; the inner
//! transaction's era must hold the last block of the key, the two transactions must share a
//! genesis hash, and an inner transaction of the outer signer must take the next nonce.

use core::error::Error;
use core::fmt;

use bittensor_crypto::ss58;
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::decode::directory::PalletCallRef;
use bittensor_metadata::proof::ProofError;
use bittensor_metadata::proof::parts::{Parts, TransactionExtension};
use bittensor_metadata::registry::field::{Field, Fields};
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::schema::{self, SchemaError};
use bittensor_metadata::storage;
use bittensor_metadata::trie::Lookup;
use bittensor_metadata::value::Resolver;
use bittensor_runtime::encoding::{self, GenesisError};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::signed;
use bittensor_scale::{compact, sequence};
use bittensor_subtensor::authorization::Profile;
use bittensor_subtensor::authorization::hashed::{self, HashedScheme};
use bittensor_subtensor::authorization::pq_descriptor::{self, PqProfile};
use bittensor_subtensor::signing_transaction::{self, HeaderError, MortalHeader, MortalityError};
use bittensor_subtensor::storage_value::{self, LookupError};

use crate::ciphertext::{self, EncryptError, Scratch};
use crate::{aead, kem};

/// The pallet of the outer call.
pub const MEV_SHIELD: &[u8] = b"MevShield";

/// The outer call.
pub const SUBMIT_ENCRYPTED: &[u8] = b"submit_encrypted";

/// The field of the outer call that holds the ciphertext.
const CIPHERTEXT: &[u8] = b"ciphertext";

/// The path of Subtensor's `RuntimeCall`.
const RUNTIME_CALL_PATH: [&[u8]; 2] = [b"node_subtensor_runtime", b"RuntimeCall"];

/// The path of the Shield pallet's call enum.
const PALLET_CALL_PATH: [&[u8]; 3] = [b"pallet_shield", b"pallet", b"Call"];

/// The path of the ciphertext's type.
const BOUNDED_VEC_PATH: [&[u8]; 3] = [b"bounded_collections", b"bounded_vec", b"BoundedVec"];

/// The identifier of the nonce extension.
const CHECK_NONCE: &[u8] = b"CheckNonce";

/// The path of the nonce extension's type.
const CHECK_NONCE_PATH: [&[u8]; 3] = [b"node_subtensor_runtime", b"check_nonce", b"CheckNonce"];

/// The storage key of the next key: `MevShield`'s `NextKey`.
static NEXT_KEY_STORAGE: [u8; storage::PREFIX_BYTES] =
    storage_value::hashed_key(MEV_SHIELD, b"NextKey");

/// The storage key of the block the next key expires at: `MevShield`'s `NextKeyExpiresAt`.
static NEXT_KEY_EXPIRES_AT_STORAGE: [u8; storage::PREFIX_BYTES] =
    storage_value::hashed_key(MEV_SHIELD, b"NextKeyExpiresAt");

/// The longest era period of an outer transaction.
pub const MAX_ERA_PERIOD: u64 = 8;

/// Bytes of the outer call ahead of its ciphertext's length: the pallet and call indexes.
const CALL_INDEX_BYTES: usize = 2;

/// The pallet and call indexes of `MevShield::submit_encrypted`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallEncoding {
    /// The index of the pallet in `RuntimeCall`.
    pub pallet_index: u8,
    /// The index of the call in the pallet's call enum.
    pub call_index: u8,
}

/// The sizes a Shield transaction measures before its inner signature is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bounds {
    /// Bytes of the inner signed extrinsic.
    pub inner_extrinsic: usize,
    /// Bytes of the outer call.
    pub outer_call: usize,
    /// Bytes of the outer signed extrinsic.
    pub final_extrinsic: usize,
}

/// Authorization mode selecting a transaction's `MultiAddress` and `MultiSignature` wire sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuthorizationMode {
    /// Classical `MultiAddress::Id` signed with `scheme`.
    Classical(SigningScheme),
    /// Rotating or fixed `MultiAddress::Raw` authorization profile.
    Profile(Profile),
}

impl AuthorizationMode {
    /// Returns the `MultiSignature` scheme carried on the wire for this mode.
    ///
    /// Post-quantum profiles carry [`bittensor_subtensor::authorization::CARRIER_SIGNATURE`] inside
    /// `MultiSignature::Ed25519`.
    // laws: unverified -- matches foreign bittensor_runtime and bittensor_subtensor enum types
    #[must_use]
    pub const fn signature_scheme(self) -> SigningScheme {
        match self {
            Self::Classical(scheme) => scheme,
            Self::Profile(Profile::HashedSr25519) => SigningScheme::Sr25519,
            Self::Profile(
                Profile::HashedEd25519
                | Profile::MlDsa65Rotating
                | Profile::MlDsa65Fixed
                | Profile::Falcon512Rotating
                | Profile::Falcon512Fixed
                | Profile::Falcon1024Rotating
                | Profile::Falcon1024Fixed,
            ) => SigningScheme::Ed25519,
        }
    }

    /// Returns the encoded `MultiAddress` byte length including its variant tag and, for
    /// `MultiAddress::Raw`, its compact length prefix.
    // laws: unverified -- calls foreign bittensor_runtime and bittensor_subtensor sizing helpers
    #[must_use]
    pub fn address_len(self) -> Option<usize> {
        match self {
            Self::Classical(_) => Some(extrinsic::ACCOUNT_ID_ADDRESS_BYTES),
            Self::Profile(profile) => signed::Address::raw_encoded_len(profile.proof_bytes()),
        }
    }

    /// Returns the encoded byte length of a signed extrinsic using this mode, `extension_len`
    /// bytes of extension values, and a `call_len`-byte call, or `None` on overflow.
    // laws: unverified -- calls foreign bittensor_runtime and bittensor_subtensor sizing helpers
    #[must_use]
    pub fn extrinsic_len(self, extension_len: usize, call_len: usize) -> Option<usize> {
        match self {
            Self::Classical(scheme) => signed::encoded_len(scheme, extension_len, call_len),
            Self::Profile(profile) => signed::encoded_len_with_raw_address(
                profile.proof_bytes(),
                self.signature_scheme(),
                extension_len,
                call_len,
            ),
        }
    }
}

/// Selected authorization modes and payload byte lengths for [`bounds_for`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoundsInput {
    /// Authorization mode of the inner signed extrinsic.
    pub inner_mode: AuthorizationMode,
    /// Bytes of the inner transaction's encoded extension values.
    pub inner_extension_len: usize,
    /// Bytes of the inner transaction's encoded call.
    pub inner_call_len: usize,
    /// Authorization mode of the outer `MevShield::submit_encrypted` extrinsic.
    pub outer_mode: AuthorizationMode,
    /// Bytes of the outer transaction's encoded extension values.
    pub outer_extension_len: usize,
}

/// Rotating Hashed v1 commitment-chain values (`32`-byte commitments).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HashedAuthority<'bytes> {
    /// Selected Hashed v1 scheme (`Sr25519` or `Ed25519`).
    pub scheme: HashedScheme,
    /// Active signing generation for this transaction.
    pub generation: u64,
    /// Active 32-byte key commitment consumed by this transaction.
    pub current_commitment: &'bytes [u8; hashed::COMMITMENT_BYTES],
    /// Next 32-byte key commitment committed by this transaction.
    pub next_commitment: &'bytes [u8; hashed::COMMITMENT_BYTES],
}

/// Rotating or fixed post-quantum commitment-chain values (`64`-byte commitments).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PostQuantumAuthority<'bytes> {
    /// Selected post-quantum profile (ML-DSA-65, Falcon-512, or Falcon-1024).
    pub profile: PqProfile,
    /// Active signing generation (`0` for fixed profiles).
    pub generation: u64,
    /// Active 64-byte key commitment consumed by this transaction.
    pub current_commitment: &'bytes [u8; pq_descriptor::COMMITMENT_BYTES],
    /// Next 64-byte key commitment committed by this transaction.
    pub next_commitment: &'bytes [u8; pq_descriptor::COMMITMENT_BYTES],
}

/// Authorization profile and commitment-chain values of one transaction in a Shield composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AccountAuthority<'bytes> {
    /// Classical `MultiAddress::Id` transaction with no key-rotation commitment chain.
    Classical(SigningScheme),
    /// Hashed v1 rotating classical authorization (`32`-byte commitments).
    Hashed(HashedAuthority<'bytes>),
    /// Post-quantum rotating or fixed authorization (`64`-byte commitments).
    PostQuantum(PostQuantumAuthority<'bytes>),
}

impl AccountAuthority<'_> {
    /// Returns the [`AuthorizationMode`] corresponding to this authority.
    // laws: unverified -- matches foreign bittensor_runtime and bittensor_subtensor enum types
    #[must_use]
    pub const fn mode(&self) -> AuthorizationMode {
        match *self {
            Self::Classical(scheme) => AuthorizationMode::Classical(scheme),
            Self::Hashed(authority) => match authority.scheme {
                HashedScheme::Sr25519 => AuthorizationMode::Profile(Profile::HashedSr25519),
                HashedScheme::Ed25519 => AuthorizationMode::Profile(Profile::HashedEd25519),
            },
            Self::PostQuantum(authority) => match authority.profile {
                PqProfile::MlDsaRotating => AuthorizationMode::Profile(Profile::MlDsa65Rotating),
                PqProfile::MlDsaFixed => AuthorizationMode::Profile(Profile::MlDsa65Fixed),
                PqProfile::Falcon512Rotating => {
                    AuthorizationMode::Profile(Profile::Falcon512Rotating)
                }
                PqProfile::Falcon512Fixed => AuthorizationMode::Profile(Profile::Falcon512Fixed),
                PqProfile::Falcon1024Rotating => {
                    AuthorizationMode::Profile(Profile::Falcon1024Rotating)
                }
                PqProfile::Falcon1024Fixed => AuthorizationMode::Profile(Profile::Falcon1024Fixed),
            },
        }
    }
}

/// Permanent account, nonce, and authorization of one transaction in a Shield composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransactionAuthority<'bytes> {
    /// Permanent 32-byte account identifier of the transaction signer.
    pub account: &'bytes [u8; ss58::ACCOUNT_ID_BYTES],
    /// Transaction nonce from `CheckNonce`.
    pub nonce: u32,
    /// Authorization profile and commitment-chain values.
    pub authority: AccountAuthority<'bytes>,
}

/// Outer-to-inner authority pair validated by [`validate_successor_authority`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SuccessorAuthority<'bytes> {
    /// Outer `MevShield::submit_encrypted` carrier transaction authority (executes first).
    pub outer: TransactionAuthority<'bytes>,
    /// Inner shielded transaction authority (executes second, once unshielded).
    pub inner: TransactionAuthority<'bytes>,
}

/// Validated outer-to-inner authority relationship returned by [`validate_successor_authority`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValidatedSuccessor {
    /// Outer and inner transactions share one permanent account under a verified successor
    /// nonce, authorization mode, and commitment transition.
    SameAccount {
        /// Shared authorization mode of both transactions.
        mode: AuthorizationMode,
    },
    /// Outer and inner transactions use distinct permanent accounts, each satisfying its own
    /// standalone authorization invariants.
    DifferentAccount {
        /// Authorization mode of the outer carrier transaction.
        outer_mode: AuthorizationMode,
        /// Authorization mode of the inner shielded transaction.
        inner_mode: AuthorizationMode,
    },
}

/// Why outer and inner transaction authorities do not form a valid Shield composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuccessorAuthorityError {
    /// Same-account inner `current_commitment` does not match the outer transaction's successor
    /// commitment (`outer.next_commitment` for rotating profiles, `outer.current_commitment` for
    /// fixed post-quantum profiles).
    CommitmentMismatch,
    /// A fixed post-quantum transaction changed its commitment
    /// (`next_commitment != current_commitment`).
    FixedCommitmentChanged,
    /// Same-account rotating inner `generation` is not `outer.generation + 1`.
    GenerationMismatch,
    /// A rotating transaction has `generation == u64::MAX` and cannot advance.
    GenerationOverflow,
    /// A fixed post-quantum transaction has a non-zero `generation`.
    NonZeroFixedGeneration,
    /// Same-account inner `nonce` is not `outer.nonce + 1`.
    NonceMismatch,
    /// Same-account outer `nonce` is `u32::MAX` and cannot advance.
    NonceOverflow,
    /// Same-account inner and outer transactions use different authorization modes or profiles.
    ProfileMismatch,
    /// A rotating transaction reuses its current commitment as `next_commitment`.
    UnchangedCommitment,
    /// A transaction supplies an all-zero current or next commitment.
    ZeroCommitment,
}

impl fmt::Display for SuccessorAuthorityError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::CommitmentMismatch => {
                "same-account inner commitment does not match outer successor commitment"
            }
            Self::FixedCommitmentChanged => "fixed post-quantum transaction changed its commitment",
            Self::GenerationMismatch => {
                "same-account inner generation does not follow outer generation"
            }
            Self::GenerationOverflow => "rotating transaction generation overflows u64",
            Self::NonZeroFixedGeneration => {
                "fixed post-quantum transaction has a non-zero generation"
            }
            Self::NonceMismatch => "same-account inner nonce does not follow outer nonce",
            Self::NonceOverflow => "same-account outer nonce overflows u32",
            Self::ProfileMismatch => {
                "same-account transactions use different authorization profiles"
            }
            Self::UnchangedCommitment => {
                "rotating transaction reuses its current commitment as next commitment"
            }
            Self::ZeroCommitment => "transaction supplies an all-zero commitment",
        })
    }
}

impl Error for SuccessorAuthorityError {}

/// The inner transaction a Shield transaction seals.
#[derive(Debug, Clone, Copy)]
pub struct Inner<'parts, 'bytes> {
    /// Its proof and extension values.
    pub parts: &'parts Parts<'bytes>,
    /// Its mortal header, or `None` for an immortal transaction.
    pub mortal: Option<MortalHeader>,
    /// Its signer.
    pub account: &'parts [u8; ss58::ACCOUNT_ID_BYTES],
}

/// The outer transaction that carries the sealed inner one.
#[derive(Debug, Clone, Copy)]
pub struct Outer<'parts, 'bytes> {
    /// The inner transaction's proof with the outer extension values.
    pub parts: &'parts Parts<'bytes>,
    /// The header the outer era starts at.
    pub encoded_header: &'parts [u8],
    /// Its signer.
    pub account: &'parts [u8; ss58::ACCOUNT_ID_BYTES],
}

/// What the outer header's state binds a Shield transaction to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Binding<'bytes> {
    /// The indexes of the outer call.
    pub call: CallEncoding,
    /// The outer header.
    pub header: MortalHeader,
    /// The next key, in the state proof.
    pub next_key: &'bytes [u8; kem::ENCAPSULATION_KEY_BYTES],
    /// The block the next key expires at.
    pub next_key_expires_at: u32,
}

/// Why a Shield transaction's sizes overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundsError {
    /// A size overflows, or the ciphertext would exceed its limit.
    TooLarge,
}

impl fmt::Display for BoundsError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::TooLarge => "shield transaction size exceeds bounds",
        })
    }
}

impl Error for BoundsError {}

/// Why an extension's nonce is not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonceError {
    /// The proof's extensions are unreadable.
    InvalidProof(ProofError),
    /// The nonce extension's type is not Subtensor's.
    InvalidType(SchemaError),
    /// The nonce extension is missing, or its values are not one compact `u32`.
    MetadataMismatch,
}

impl From<ProofError> for NonceError {
    // laws: unverified -- wraps foreign bittensor_metadata proof error type
    fn from(source: ProofError) -> Self {
        Self::InvalidProof(source)
    }
}

impl From<SchemaError> for NonceError {
    // laws: unverified -- wraps foreign bittensor_metadata schema error type
    fn from(source: SchemaError) -> Self {
        Self::InvalidType(source)
    }
}

impl fmt::Display for NonceError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidProof(_) => "shield transaction proof extensions are unreadable",
            Self::InvalidType(_) => "CheckNonce extension type does not match Subtensor schema",
            Self::MetadataMismatch => "CheckNonce extension is missing or not one compact u32",
        })
    }
}

impl Error for NonceError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidProof(source) => Some(source),
            Self::InvalidType(source) => Some(source),
            Self::MetadataMismatch => None,
        }
    }
}

/// Why a Shield transaction is not bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindError {
    /// The transactions have other genesis hashes.
    GenesisHashMismatch,
    /// The outer call type has no `MevShield::submit_encrypted` of Subtensor's shape.
    InvalidCall(SchemaError),
    /// A transaction gives no genesis hash.
    InvalidGenesis(GenesisError),
    /// The outer header is not bound to the outer era.
    InvalidHeader(HeaderError),
    /// The next key is not a canonical ML-KEM-768 encapsulation key.
    InvalidKey,
    /// The outer mortality is not readable.
    InvalidMortality(MortalityError),
    /// A transaction's nonce is not read.
    InvalidNonce(NonceError),
    /// The state proof does not give a storage value.
    InvalidStorage(LookupError),
    /// The outer header's block is not before the key's expiry.
    KeyExpired,
    /// A storage value is not complete.
    Malformed,
    /// The inner and outer proofs commit to different metadata.
    MetadataMismatch,
    /// The inner transaction of the outer signer does not take the next nonce.
    NonceMismatch,
    /// The outer era is longer than [`MAX_ERA_PERIOD`], or the inner era does not hold the
    /// key's last block.
    ValidityMismatch,
}

impl From<SchemaError> for BindError {
    // laws: unverified -- wraps foreign bittensor_metadata schema error type
    fn from(source: SchemaError) -> Self {
        Self::InvalidCall(source)
    }
}

impl From<GenesisError> for BindError {
    // laws: unverified -- wraps foreign bittensor_runtime genesis error type
    fn from(source: GenesisError) -> Self {
        Self::InvalidGenesis(source)
    }
}

impl From<HeaderError> for BindError {
    // laws: unverified -- wraps foreign bittensor_subtensor header error type
    fn from(source: HeaderError) -> Self {
        Self::InvalidHeader(source)
    }
}

impl From<MortalityError> for BindError {
    // laws: unverified -- wraps foreign bittensor_subtensor mortality error type
    fn from(source: MortalityError) -> Self {
        Self::InvalidMortality(source)
    }
}

impl From<NonceError> for BindError {
    // laws: unverified -- wraps nonce error containing foreign bittensor_metadata error types
    fn from(source: NonceError) -> Self {
        Self::InvalidNonce(source)
    }
}

impl From<LookupError> for BindError {
    // laws: unverified -- wraps foreign bittensor_subtensor storage lookup error type
    fn from(source: LookupError) -> Self {
        Self::InvalidStorage(source)
    }
}

impl fmt::Display for BindError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::GenesisHashMismatch => {
                "inner and outer transactions use different genesis hashes"
            }
            Self::InvalidCall(_) => {
                "outer call type does not match Subtensor's MevShield::submit_encrypted"
            }
            Self::InvalidGenesis(_) => "transaction does not provide a valid genesis hash",
            Self::InvalidHeader(_) => "outer header is not bound to the outer era",
            Self::InvalidKey => "next key is not a canonical ML-KEM-768 encapsulation key",
            Self::InvalidMortality(_) => "outer transaction mortality is unreadable",
            Self::InvalidNonce(_) => "transaction nonce is unreadable",
            Self::InvalidStorage(_) => "state proof does not provide required storage value",
            Self::KeyExpired => "outer header block is not before next key expiry",
            Self::Malformed => "shield storage value or header field is malformed",
            Self::MetadataMismatch => "inner and outer proofs commit to different metadata",
            Self::NonceMismatch => "same-account inner transaction does not take the next nonce",
            Self::ValidityMismatch => "transaction era does not satisfy shield validity bounds",
        })
    }
}

impl Error for BindError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidCall(source) => Some(source),
            Self::InvalidGenesis(source) => Some(source),
            Self::InvalidHeader(source) => Some(source),
            Self::InvalidMortality(source) => Some(source),
            Self::InvalidNonce(source) => Some(source),
            Self::InvalidStorage(source) => Some(source),
            Self::GenesisHashMismatch
            | Self::InvalidKey
            | Self::KeyExpired
            | Self::Malformed
            | Self::MetadataMismatch
            | Self::NonceMismatch
            | Self::ValidityMismatch => None,
        }
    }
}

/// Why a sealed outer call is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealError {
    /// The next key is not canonical.
    InvalidKey,
    /// The call is longer than its buffer, or the ciphertext than its limit.
    TooLarge,
}

impl fmt::Display for SealError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidKey => "next key is not a canonical ML-KEM-768 encapsulation key",
            Self::TooLarge => "sealed outer call exceeds buffer or ciphertext limit",
        })
    }
}

impl Error for SealError {}

/// Returns `MevShield::submit_encrypted` of the call type `call_type`.
///
/// `RuntimeCall`, the pallet's call enum and the ciphertext's `BoundedVec<u8>` must have
/// Subtensor's paths and shapes.
// laws: unverified -- generic Resolver parameter queries foreign bittensor_metadata schema
pub fn submit_call<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    call_type: TypeId,
) -> Result<PalletCallRef<'bytes>, SchemaError> {
    let runtime_call = resolver.portable_type(call_type).map_err(looked_up)?;
    if !schema::path_equals(&runtime_call.path, &RUNTIME_CALL_PATH)? {
        return Err(SchemaError::MetadataMismatch);
    }
    let TypeDef::Variant(pallets) = runtime_call.type_def else {
        return Err(SchemaError::MetadataMismatch);
    };
    let pallet =
        pallets.by_name(MEV_SHIELD).map_err(viewed)?.ok_or(SchemaError::MetadataMismatch)?;
    let pallet_call = only_field(&pallet.fields)?;
    if pallet_call.name.is_some() {
        return Err(SchemaError::MetadataMismatch);
    }
    let calls = resolver.portable_type(pallet_call.ty).map_err(looked_up)?;
    if !schema::path_equals(&calls.path, &PALLET_CALL_PATH)? {
        return Err(SchemaError::MetadataMismatch);
    }
    let TypeDef::Variant(calls) = calls.type_def else {
        return Err(SchemaError::MetadataMismatch);
    };
    let submit =
        calls.by_name(SUBMIT_ENCRYPTED).map_err(viewed)?.ok_or(SchemaError::MetadataMismatch)?;
    let ciphertext = only_field(&submit.fields)?;
    if ciphertext.name != Some(CIPHERTEXT) {
        return Err(SchemaError::MetadataMismatch);
    }
    require_byte_sequence(resolver, ciphertext.ty)?;
    Ok(PalletCallRef { pallet_index: pallet.index, call: submit })
}

/// Returns the indexes of `MevShield::submit_encrypted` of the call type `call_type`.
// laws: unverified -- generic Resolver parameter queries foreign bittensor_metadata schema
pub fn call_encoding<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    call_type: TypeId,
) -> Result<CallEncoding, SchemaError> {
    let found = submit_call(resolver, call_type)?;
    Ok(CallEncoding { pallet_index: found.pallet_index, call_index: found.call.index })
}

/// Returns the bytes of an outer call that carries a `ciphertext_len`-byte ciphertext, or `None`
/// when the length exceeds SCALE's `u32` sequence domain or overflows `usize`.
// laws: unverified -- computes SCALE sequence byte length via foreign bittensor_scale
#[must_use]
pub fn call_len(ciphertext_len: usize) -> Option<usize> {
    let sequence_len = sequence::byte_len::<u8>(ciphertext_len).ok()?;
    CALL_INDEX_BYTES.checked_add(sequence_len)
}

/// Returns the sizes of a classical Shield transaction assuming the longest classical signature
/// (`ECDSA`) on both inner and outer transactions.
///
/// The inner transaction has `inner_extension_len` bytes of extension values and an
/// `inner_call_len`-byte call; the outer one has `outer_extension_len` bytes of extension
/// values.
// laws: unverified -- delegates to bounds_for over foreign bittensor_runtime and bittensor_scale sizing
pub fn bounds(
    inner_extension_len: usize,
    inner_call_len: usize,
    outer_extension_len: usize,
) -> Result<Bounds, BoundsError> {
    bounds_for(&BoundsInput {
        inner_mode: AuthorizationMode::Classical(SigningScheme::Ecdsa),
        inner_extension_len,
        inner_call_len,
        outer_mode: AuthorizationMode::Classical(SigningScheme::Ecdsa),
        outer_extension_len,
    })
}

/// Returns the exact sizes of a Shield transaction for selected inner and outer authorization
/// modes without assuming a post-quantum proof for classical transactions.
// laws: unverified -- computes extrinsic and call bounds via foreign bittensor_runtime and bittensor_scale
pub fn bounds_for(input: &BoundsInput) -> Result<Bounds, BoundsError> {
    let inner_extrinsic = input
        .inner_mode
        .extrinsic_len(input.inner_extension_len, input.inner_call_len)
        .ok_or(BoundsError::TooLarge)?;
    let sealed =
        ciphertext::encoded_len(inner_extrinsic).map_err(|_unsized| BoundsError::TooLarge)?;
    let outer_call = call_len(sealed).ok_or(BoundsError::TooLarge)?;
    let final_extrinsic = input
        .outer_mode
        .extrinsic_len(input.outer_extension_len, outer_call)
        .ok_or(BoundsError::TooLarge)?;
    Ok(Bounds { inner_extrinsic, outer_call, final_extrinsic })
}

/// Validates outer-to-inner authority composition for a Shield transaction and returns the
/// validated relationship.
///
/// Both outer and inner authorities must first satisfy their own profile's invariants:
/// rotating profiles require `generation != u64::MAX`, non-zero commitments, and
/// `next_commitment != current_commitment`; fixed post-quantum profiles require `generation == 0`,
/// a non-zero commitment, and `next_commitment == current_commitment`.
///
/// When `pair.outer.account == pair.inner.account`, the two transactions must share the same
/// [`AuthorizationMode`] with `inner.nonce == outer.nonce + 1` (checked), and either
/// `inner.generation == outer.generation + 1` with `inner.current_commitment == outer.next_commitment`
/// for rotating profiles or identical commitments for fixed post-quantum profiles.
///
/// When `pair.outer.account != pair.inner.account`, nonces, profiles, generations, and commitment
/// chains are independent.
// laws: unverified -- validates authorities carrying foreign bittensor_runtime and bittensor_subtensor types
pub fn validate_successor_authority(
    pair: &SuccessorAuthority<'_>,
) -> Result<ValidatedSuccessor, SuccessorAuthorityError> {
    let outer_mode = validate_account_authority(&pair.outer.authority)?;
    let inner_mode = validate_account_authority(&pair.inner.authority)?;
    if pair.outer.account != pair.inner.account {
        return Ok(ValidatedSuccessor::DifferentAccount { outer_mode, inner_mode });
    }
    if outer_mode != inner_mode {
        return Err(SuccessorAuthorityError::ProfileMismatch);
    }
    let expected_nonce =
        pair.outer.nonce.checked_add(1).ok_or(SuccessorAuthorityError::NonceOverflow)?;
    if pair.inner.nonce != expected_nonce {
        return Err(SuccessorAuthorityError::NonceMismatch);
    }
    validate_same_account_authority(outer_mode, &pair.outer.authority, &pair.inner.authority)
}

/// Binds a Shield transaction after the outer extension values are read.
///
/// The checks run in order: the outer call, the outer header, the next key and its expiry,
/// the eras, the genesis hashes and the nonces.
// laws: unverified -- generic Lookup parameter binds foreign metadata, header, and storage proofs
pub fn bind<'bytes, L: Lookup<'bytes> + ?Sized>(
    inner: &Inner<'_, '_>,
    outer: &Outer<'_, '_>,
    proof: &L,
) -> Result<Binding<'bytes>, BindError> {
    let view = outer.parts.view();
    if inner.parts.view().digest() != view.digest() {
        return Err(BindError::MetadataMismatch);
    }
    let call = call_encoding(view, view.call_ty())?;
    let mortality = signing_transaction::decode_mortality(outer.parts)?;
    let header =
        signing_transaction::validate_header(view.info(), &mortality, outer.encoded_header, proof)?;
    let state_root = header.state_root(outer.encoded_header).ok_or(BindError::Malformed)?;
    let next_key = storage_value::lookup(&state_root, &NEXT_KEY_STORAGE, proof)?;
    let next_key = decode_next_key(next_key)?;
    let expiry = storage_value::lookup(&state_root, &NEXT_KEY_EXPIRES_AT_STORAGE, proof)?;
    let next_key_expires_at = decode_next_key_expires_at(expiry)?;
    let expires_at = u64::from(next_key_expires_at);
    if header.number >= expires_at {
        return Err(BindError::KeyExpired);
    }
    if header.period > MAX_ERA_PERIOD {
        return Err(BindError::ValidityMismatch);
    }
    if let Some(era) = inner.mortal {
        let last = expires_at.saturating_sub(1);
        if last < era.number || last >= era.number.saturating_add(era.period) {
            return Err(BindError::ValidityMismatch);
        }
    }
    let inner_genesis = encoding::genesis_hash(inner.parts)?;
    let outer_genesis = encoding::genesis_hash(outer.parts)?;
    if inner_genesis != outer_genesis {
        return Err(BindError::GenesisHashMismatch);
    }
    if inner.account == outer.account {
        let inner_nonce = checked_nonce(inner.parts)?;
        let outer_nonce = checked_nonce(outer.parts)?;
        if outer_nonce.checked_add(1) != Some(inner_nonce) {
            return Err(BindError::NonceMismatch);
        }
    }
    Ok(Binding { call, header, next_key, next_key_expires_at })
}

/// Seals `inner_extrinsic` to `next_key` into the outer call `MevShield::submit_encrypted`.
///
/// The call of `call` is written at the front of `output`, and its length returned. The ML-KEM
/// scratch is wiped, and the shared secret once the extrinsic is encrypted.
// laws: unverified -- splits output slices and seals via ML-KEM, AEAD, and bittensor_scale
pub fn seal(
    call: CallEncoding,
    next_key: &[u8; kem::ENCAPSULATION_KEY_BYTES],
    inner_extrinsic: &[u8],
    encapsulation_seed: &[u8; kem::SEED_BYTES],
    nonce: &[u8; aead::NONCE_BYTES],
    scratch: &mut Scratch,
    output: &mut [u8],
) -> Result<usize, SealError> {
    let sealed_len =
        ciphertext::encoded_len(inner_extrinsic.len()).map_err(|_unsized| SealError::TooLarge)?;
    let total_len = call_len(sealed_len).ok_or(SealError::TooLarge)?;
    let prefix_len = total_len.saturating_sub(sealed_len);
    let outer_call = output.get_mut(..total_len).ok_or(SealError::TooLarge)?;
    let (prefix, sealed) =
        outer_call.split_at_mut_checked(prefix_len).ok_or(SealError::TooLarge)?;
    match ciphertext::encrypt(next_key, inner_extrinsic, encapsulation_seed, nonce, scratch, sealed)
    {
        Ok(_) => {}
        Err(EncryptError::InvalidKey(_)) => return Err(SealError::InvalidKey),
        Err(EncryptError::InvalidSize(_) | EncryptError::OutputTooSmall { required: _ }) => {
            return Err(SealError::TooLarge);
        }
    }
    let (indexes, length) =
        prefix.split_first_chunk_mut::<CALL_INDEX_BYTES>().ok_or(SealError::TooLarge)?;
    *indexes = [call.pallet_index, call.call_index];
    let length_value = u128::try_from(sealed_len).map_err(|_unwidened| SealError::TooLarge)?;
    let _: usize =
        compact::encode_into(length_value, length).map_err(|_unencoded| SealError::TooLarge)?;
    Ok(total_len)
}

/// Returns the next key of its encoded storage value.
///
/// The key must be a canonical ML-KEM-768 encapsulation key.
// laws: unverified -- decodes SCALE byte sequence and validates 384 ML-KEM coefficient triples
pub fn decode_next_key(encoded: &[u8]) -> Result<&[u8; kem::ENCAPSULATION_KEY_BYTES], BindError> {
    let (key, rest) = sequence::decode_bytes(encoded).map_err(|_undecoded| BindError::Malformed)?;
    if !rest.is_empty() {
        return Err(BindError::Malformed);
    }
    let key = key.as_array::<{ kem::ENCAPSULATION_KEY_BYTES }>().ok_or(BindError::InvalidKey)?;
    kem::validate_encapsulation_key(key).map_err(|_noncanonical| BindError::InvalidKey)
}

/// Returns the expiry of its encoded storage value, one little-endian `u32`.
// laws: unverified -- converts four-byte slice via core::slice::as_array and returns BindError
pub fn decode_next_key_expires_at(encoded: &[u8]) -> Result<u32, BindError> {
    let bytes = encoded.as_array::<{ size_of::<u32>() }>().ok_or(BindError::Malformed)?;
    Ok(u32::from_le_bytes(*bytes))
}

/// Returns the nonce of `parts`' `CheckNonce` extension without checking its schema.
// laws: unverified -- reads foreign bittensor_metadata proof parts and bittensor_scale compact integer
pub fn nonce(parts: &Parts<'_>) -> Result<u32, NonceError> {
    let extension =
        parts.extension_by_identifier(CHECK_NONCE)?.ok_or(NonceError::MetadataMismatch)?;
    decode_nonce(&extension)
}

/// Returns the nonce of `parts`' `CheckNonce` extension once its type is Subtensor's
/// `CheckNonce` of one compact `u32`.
// laws: unverified -- validates foreign bittensor_metadata CheckNonce schema and decodes SCALE compact u32
pub fn checked_nonce(parts: &Parts<'_>) -> Result<u32, NonceError> {
    let extension =
        parts.extension_by_identifier(CHECK_NONCE)?.ok_or(NonceError::MetadataMismatch)?;
    let view = parts.view();
    schema::require_path(view, extension.explicit_type_id, &CHECK_NONCE_PATH)?;
    schema::require_void(view, extension.implicit_type_id)?;
    let compact_type = schema::require_single_unnamed_field(view, extension.explicit_type_id)?;
    let resolved = view
        .portable_type(compact_type)
        .map_err(|failure| NonceError::InvalidType(looked_up(failure)))?;
    let TypeDef::Compact(nonce_type) = resolved.type_def else {
        return Err(NonceError::MetadataMismatch);
    };
    schema::require_primitive(view, nonce_type, Primitive::U32)?;
    decode_nonce(&extension)
}

/// Decodes the compact `u32` nonce from a `CheckNonce` extension whose implicit bytes are empty.
fn decode_nonce(extension: &TransactionExtension<'_>) -> Result<u32, NonceError> {
    if !extension.implicit.is_empty() {
        return Err(NonceError::MetadataMismatch);
    }
    let (value, rest) = compact::decode::<u32>(extension.explicit)
        .map_err(|_undecoded| NonceError::MetadataMismatch)?;
    if !rest.is_empty() {
        return Err(NonceError::MetadataMismatch);
    }
    Ok(value)
}

/// Validates the standalone invariants of one transaction's [`AccountAuthority`] and returns its
/// [`AuthorizationMode`].
fn validate_account_authority(
    authority: &AccountAuthority<'_>,
) -> Result<AuthorizationMode, SuccessorAuthorityError> {
    let mode = authority.mode();
    match *authority {
        AccountAuthority::Classical(_) => Ok(mode),
        AccountAuthority::Hashed(hashed) => {
            let _: u64 = validate_rotating_authority(
                hashed.generation,
                hashed.current_commitment,
                hashed.next_commitment,
            )?;
            Ok(mode)
        }
        AccountAuthority::PostQuantum(pq) => {
            let _: u64 = if pq.profile.is_rotating() {
                validate_rotating_authority(
                    pq.generation,
                    pq.current_commitment,
                    pq.next_commitment,
                )?
            } else {
                validate_fixed_authority(pq.generation, pq.current_commitment, pq.next_commitment)?
            };
            Ok(mode)
        }
    }
}

/// Validates standalone rotating invariants (non-exhausted generation and distinct non-zero
/// commitments) and returns the next generation.
fn validate_rotating_authority<const N: usize>(
    generation: u64,
    current_commitment: &[u8; N],
    next_commitment: &[u8; N],
) -> Result<u64, SuccessorAuthorityError> {
    let next_generation =
        generation.checked_add(1).ok_or(SuccessorAuthorityError::GenerationOverflow)?;
    let zero = [0_u8; N];
    if *current_commitment == zero || *next_commitment == zero {
        return Err(SuccessorAuthorityError::ZeroCommitment);
    }
    if next_commitment == current_commitment {
        return Err(SuccessorAuthorityError::UnchangedCommitment);
    }
    Ok(next_generation)
}

/// Validates standalone fixed post-quantum invariants (generation `0`, non-zero commitment, and
/// `next_commitment == current_commitment`) and returns the validated generation.
fn validate_fixed_authority(
    generation: u64,
    current_commitment: &[u8; pq_descriptor::COMMITMENT_BYTES],
    next_commitment: &[u8; pq_descriptor::COMMITMENT_BYTES],
) -> Result<u64, SuccessorAuthorityError> {
    if generation != 0 {
        return Err(SuccessorAuthorityError::NonZeroFixedGeneration);
    }
    let zero = [0_u8; pq_descriptor::COMMITMENT_BYTES];
    if *current_commitment == zero || *next_commitment == zero {
        return Err(SuccessorAuthorityError::ZeroCommitment);
    }
    if next_commitment != current_commitment {
        return Err(SuccessorAuthorityError::FixedCommitmentChanged);
    }
    Ok(generation)
}

/// Validates same-account outer-to-inner authority transition after mode and nonce checks pass.
fn validate_same_account_authority(
    mode: AuthorizationMode,
    outer: &AccountAuthority<'_>,
    inner: &AccountAuthority<'_>,
) -> Result<ValidatedSuccessor, SuccessorAuthorityError> {
    match (*outer, *inner) {
        (AccountAuthority::Classical(_), AccountAuthority::Classical(_)) => {
            Ok(ValidatedSuccessor::SameAccount { mode })
        }
        (AccountAuthority::Hashed(outer), AccountAuthority::Hashed(inner)) => {
            let _: u64 = validate_rotating_successor(
                outer.generation,
                outer.next_commitment,
                inner.generation,
                inner.current_commitment,
            )?;
            Ok(ValidatedSuccessor::SameAccount { mode })
        }
        (AccountAuthority::PostQuantum(outer), AccountAuthority::PostQuantum(inner)) => {
            if outer.profile.is_rotating() {
                let _: u64 = validate_rotating_successor(
                    outer.generation,
                    outer.next_commitment,
                    inner.generation,
                    inner.current_commitment,
                )?;
            } else if inner.current_commitment != outer.current_commitment {
                return Err(SuccessorAuthorityError::CommitmentMismatch);
            }
            Ok(ValidatedSuccessor::SameAccount { mode })
        }
        (
            AccountAuthority::Classical(_),
            AccountAuthority::Hashed(_) | AccountAuthority::PostQuantum(_),
        )
        | (
            AccountAuthority::Hashed(_),
            AccountAuthority::Classical(_) | AccountAuthority::PostQuantum(_),
        )
        | (
            AccountAuthority::PostQuantum(_),
            AccountAuthority::Classical(_) | AccountAuthority::Hashed(_),
        ) => Err(SuccessorAuthorityError::ProfileMismatch),
    }
}

/// Validates that a same-account rotating inner transaction advances generation by `1` and binds
/// its `current_commitment` to `outer_next`, returning the verified inner generation.
fn validate_rotating_successor<const N: usize>(
    outer_generation: u64,
    outer_next: &[u8; N],
    inner_generation: u64,
    inner_current: &[u8; N],
) -> Result<u64, SuccessorAuthorityError> {
    let expected_generation =
        outer_generation.checked_add(1).ok_or(SuccessorAuthorityError::GenerationOverflow)?;
    if inner_generation != expected_generation {
        return Err(SuccessorAuthorityError::GenerationMismatch);
    }
    if inner_current != outer_next {
        return Err(SuccessorAuthorityError::CommitmentMismatch);
    }
    Ok(inner_generation)
}

/// Requires `type_id` to be a `BoundedVec` of bytes.
fn require_byte_sequence<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
) -> Result<(), SchemaError> {
    schema::require_path(resolver, type_id, &BOUNDED_VEC_PATH)?;
    let inner = schema::require_single_unnamed_field(resolver, type_id)?;
    let TypeDef::Sequence(item) = resolver.portable_type(inner).map_err(looked_up)?.type_def else {
        return Err(SchemaError::MetadataMismatch);
    };
    schema::require_primitive(resolver, item, Primitive::U8)
}

/// Returns the one field of a variant whose field list holds one field.
fn only_field<'bytes>(fields: &Fields<'bytes>) -> Result<Field<'bytes>, SchemaError> {
    if fields.len() != 1 {
        return Err(SchemaError::MetadataMismatch);
    }
    let mut iter = fields.iter();
    let field = iter.next().ok_or(SchemaError::MetadataMismatch)?.map_err(viewed)?;
    if iter.next().transpose().map_err(viewed)?.is_some() {
        return Err(SchemaError::MetadataMismatch);
    }
    Ok(field)
}

/// The schema error of a failed lookup.
const fn looked_up(failure: QueryError) -> SchemaError {
    match failure {
        QueryError::Malformed => SchemaError::Malformed,
        QueryError::UnknownType => SchemaError::UnknownType,
    }
}

/// The schema error of an unreadable variant or field list.
const fn viewed(_: ViewError) -> SchemaError {
    SchemaError::Malformed
}

#[cfg(test)]
mod tests;
