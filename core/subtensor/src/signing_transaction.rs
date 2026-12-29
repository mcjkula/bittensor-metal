//! A transaction bound for signing: its proof, its mortality and, for a mortal transaction, the
//! block header its era starts at and the runtime that block runs.
//!
//! A mortal era is bound to a header whose BLAKE2b-256 is the era's implicit block hash, whose
//! number is the era's birth, and whose state proves `System::LastRuntimeUpgrade` to be the
//! proof's runtime. An immortal era is bound to the proof's genesis hash.

use core::error::Error;
use core::fmt;
use core::ops::RangeInclusive;

use bittensor_crypto::falcon::{VerifyScratch512, VerifyScratch1024};
use bittensor_crypto::mldsa::VerifyScratch;
use bittensor_crypto::secp256k1::ecdsa;
use bittensor_crypto::{ed25519, hash, sr25519, ss58, wipe};
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::proof::ProofError;
use bittensor_metadata::proof::parts::Parts;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::wire::DigestFields;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef};
use bittensor_metadata::schema::{self, SchemaError};
use bittensor_metadata::storage;
use bittensor_metadata::trie::{IndexError, Lookup, ProofIndex, ProofNodes};
use bittensor_runtime::encoding::{self, EncodingError, GenesisError, SignedEncoding};
use bittensor_runtime::era::{self, Era};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::message::{self, Payload, TransactionMessageError};
use bittensor_runtime::sign::{self, VerifyError};
use bittensor_runtime::signed::in_place::{self, InPlaceError, Placed};
use bittensor_runtime::signed::{self, Address, AddressSigner, MultiSignature, PartsError, Signer};
use bittensor_scale::{compact, sequence};

pub mod authority;
mod falcon_encode;
mod hashed_encode;
mod mldsa_encode;

use crate::authorization::{self, Profile, falcon, hashed, mldsa};
use crate::call_preimage::{self, RelationError};
use crate::signing_transaction::authority::{AuthorityError, HashedAuthority, PqAuthorityInput};
use crate::storage_value::{self, LookupError};

/// The extrinsic version a signing transaction encodes.
pub const EXTRINSIC_VERSION: u8 = 4;

/// Bytes of a block or state hash.
pub const HASH_BYTES: usize = hash::BLAKE2_256_BYTES;

/// The identifier of the mortality extension.
const CHECK_MORTALITY: &[u8] = b"CheckMortality";

/// The path of the mortality extension's type.
const CHECK_MORTALITY_PATH: [&[u8]; 3] =
    [b"node_subtensor_runtime", b"check_mortality", b"CheckMortality"];

/// The path of `Era`.
const ERA_PATH: [&[u8]; 4] = [extrinsic::SP_RUNTIME, b"generic", b"era", b"Era"];

/// The variant of an immortal era.
const IMMORTAL: &[u8] = b"Immortal";

/// The prefix of a mortal era's variants, `Mortal1` to `Mortal255`.
const MORTAL: &[u8] = b"Mortal";

/// The shortest and longest names of a mortal era's variant.
const MORTAL_NAMES: RangeInclusive<usize> = 7..=9;

/// The base of a mortal variant's index.
const DECIMAL: u16 = 10;

/// The digest item that carries opaque bytes.
const DIGEST_OTHER: u8 = 0;

/// The digest items that carry an engine id and bytes: consensus, seal and pre-runtime.
const DIGEST_ENGINE: RangeInclusive<u8> = 4..=6;

/// The digest item that marks a runtime environment update.
const DIGEST_RUNTIME_ENVIRONMENT_UPDATED: u8 = 8;

/// Bytes of a consensus engine id.
const ENGINE_ID_BYTES: usize = 4;

/// Hashes between the state root and the digest: the state root and the extrinsics root.
const STATE_ROOT_DISTANCE: usize = 2;

/// The storage key of the runtime a block runs: `System`'s `LastRuntimeUpgrade`.
static LAST_RUNTIME_UPGRADE: [u8; storage::PREFIX_BYTES] =
    storage_value::hashed_key(b"System", b"LastRuntimeUpgrade");

/// What a transaction's metadata gives for signing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Prepared {
    /// The variant tags of the address and of each signature.
    pub encoding: SignedEncoding,
    /// The call preimage relations of the call.
    pub relation_count: usize,
}

/// The block header a mortal era starts at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MortalHeader {
    /// The BLAKE2b-256 of the encoded header.
    pub block_hash: [u8; HASH_BYTES],
    /// The offset of the digest in the encoded header.
    pub digest_offset: usize,
    /// The block number.
    pub number: u64,
    /// The era's period.
    pub period: u64,
}

/// A transaction's mortality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mortality {
    /// Valid in every block.
    Immortal,
    /// Valid for a period from the header's block.
    Mortal(MortalHeader),
}

/// The era of a transaction with its implicit hash: the block hash of a mortal era, the genesis
/// hash of an immortal one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DecodedMortality<'bytes> {
    /// The era.
    pub era: Era,
    /// The implicit hash.
    pub implicit: &'bytes [u8],
}

/// Why a transaction's metadata gives nothing to sign it with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrepareError {
    /// The address or signature type gives no tags.
    InvalidEncoding(EncodingError),
    /// The call's preimage relations are not found.
    InvalidRelations(RelationError),
    /// The address or signature type is unknown or unreadable.
    InvalidType(QueryError),
    /// The metadata's extrinsic version is not 4.
    UnsupportedExtrinsicVersion,
}

impl From<EncodingError> for PrepareError {
    // laws: unverified -- wraps foreign bittensor_runtime encoding error type
    fn from(source: EncodingError) -> Self {
        Self::InvalidEncoding(source)
    }
}

impl From<RelationError> for PrepareError {
    fn from(source: RelationError) -> Self {
        Self::InvalidRelations(source)
    }
}

impl From<QueryError> for PrepareError {
    // laws: unverified -- wraps foreign bittensor_metadata query error type
    fn from(source: QueryError) -> Self {
        Self::InvalidType(source)
    }
}

impl fmt::Display for PrepareError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidEncoding(_) => "address or signature metadata gives no signing tags",
            Self::InvalidRelations(_) => {
                "transaction call preimage relations could not be computed"
            }
            Self::InvalidType(_) => "address or signature metadata type cannot be resolved",
            Self::UnsupportedExtrinsicVersion => "metadata extrinsic version is not supported",
        })
    }
}

impl Error for PrepareError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidEncoding(source) => Some(source),
            Self::InvalidRelations(source) => Some(source),
            Self::InvalidType(source) => Some(source),
            Self::UnsupportedExtrinsicVersion => None,
        }
    }
}

/// Why a mortality is not bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MortalityError {
    /// The immortal era's implicit hash is not the genesis hash.
    GenesisHashMismatch,
    /// The proof gives no genesis hash.
    InvalidGenesis(GenesisError),
    /// The header is not bound.
    InvalidHeader(HeaderError),
    /// The proof nodes are not indexed.
    InvalidIndex(IndexError),
    /// An immortal transaction came with a header or proof nodes.
    InvalidInput,
    /// The proof's extensions are unreadable.
    InvalidProof(ProofError),
    /// A type of the mortality extension does not have Subtensor's shape.
    InvalidType(SchemaError),
    /// The mortality extension is missing, or its values are malformed.
    Malformed,
    /// The era's variant does not have Substrate's name or fields.
    MetadataMismatch,
}

impl From<GenesisError> for MortalityError {
    // laws: unverified -- wraps foreign bittensor_runtime genesis error type
    fn from(source: GenesisError) -> Self {
        Self::InvalidGenesis(source)
    }
}

impl From<HeaderError> for MortalityError {
    // laws: unverified -- wraps header error into enum holding foreign errors
    fn from(source: HeaderError) -> Self {
        Self::InvalidHeader(source)
    }
}

impl From<IndexError> for MortalityError {
    // laws: unverified -- wraps foreign bittensor_metadata index error type
    fn from(source: IndexError) -> Self {
        Self::InvalidIndex(source)
    }
}

impl From<ProofError> for MortalityError {
    // laws: unverified -- wraps foreign bittensor_metadata proof error type
    fn from(source: ProofError) -> Self {
        Self::InvalidProof(source)
    }
}

impl From<SchemaError> for MortalityError {
    // laws: unverified -- wraps foreign bittensor_metadata schema error type
    fn from(source: SchemaError) -> Self {
        Self::InvalidType(source)
    }
}

impl fmt::Display for MortalityError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::GenesisHashMismatch => "immortal era implicit hash does not match genesis hash",
            Self::InvalidGenesis(_) => "metadata proof provides no genesis hash",
            Self::InvalidHeader(_) => "mortal block header failed validation",
            Self::InvalidIndex(_) => "storage proof nodes could not be indexed",
            Self::InvalidInput => "immortal transaction supplied unexpected header or proof nodes",
            Self::InvalidProof(_) => "transaction proof extensions could not be read",
            Self::InvalidType(_) => "mortality extension type schema does not match Subtensor",
            Self::Malformed => "mortality extension is missing or malformed",
            Self::MetadataMismatch => "era variant metadata does not match Substrate",
        })
    }
}

impl Error for MortalityError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidGenesis(source) => Some(source),
            Self::InvalidHeader(source) => Some(source),
            Self::InvalidIndex(source) => Some(source),
            Self::InvalidProof(source) => Some(source),
            Self::InvalidType(source) => Some(source),
            Self::GenesisHashMismatch
            | Self::InvalidInput
            | Self::Malformed
            | Self::MetadataMismatch => None,
        }
    }
}

/// Why a header is not bound to a mortal era.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderError {
    /// The header's hash is not the era's implicit block hash.
    BlockHashMismatch,
    /// The header's number is not the era's birth.
    EraBirthMismatch,
    /// The state proof does not give the runtime upgrade.
    InvalidUpgrade(LookupError),
    /// The header, the era or the runtime upgrade is malformed.
    Malformed,
    /// The block runs another runtime.
    MetadataMismatch,
}

impl From<LookupError> for HeaderError {
    // laws: unverified -- wraps lookup error containing foreign bittensor_metadata TrieError
    fn from(source: LookupError) -> Self {
        Self::InvalidUpgrade(source)
    }
}

impl fmt::Display for HeaderError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::BlockHashMismatch => "mortal header hash does not match era implicit hash",
            Self::EraBirthMismatch => "mortal header number does not match era birth block",
            Self::InvalidUpgrade(_) => "runtime upgrade storage proof lookup failed",
            Self::Malformed => "mortal block header or runtime upgrade value is malformed",
            Self::MetadataMismatch => "block header runtime does not match proof runtime",
        })
    }
}

impl Error for HeaderError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidUpgrade(source) => Some(source),
            Self::BlockHashMismatch
            | Self::EraBirthMismatch
            | Self::Malformed
            | Self::MetadataMismatch => None,
        }
    }
}

/// Why a signature does not sign a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigningError {
    /// The signature is malformed or does not sign the transaction for the account.
    InvalidSignature,
    /// The signing payload's length overflows.
    TooLarge,
}

impl fmt::Display for SigningError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidSignature => "signature does not verify over the transaction payload",
            Self::TooLarge => "transaction signing payload length overflows",
        })
    }
}

impl Error for SigningError {}

/// A mortal block header bound to a [`SigningTransaction`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoundHeader<'tx> {
    /// The authenticated mortal header record.
    mortal: &'tx MortalHeader,
    /// The encoded header bytes.
    encoded: &'tx [u8],
}

/// Where the transaction's explicit extensions and call sit relative to an in-place output buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InPlaceParts<'bytes> {
    /// The explicit extension values relative to the output buffer.
    pub extension: Placed<'bytes>,
    /// The call relative to the output buffer.
    pub call: Placed<'bytes>,
}

/// Why a retained [`SigningTransaction`] cannot be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    /// The transaction's mortality or mortal block header did not verify.
    InvalidMortality(MortalityError),
    /// The transaction's metadata did not give valid signing tags or call preimage relations.
    InvalidPrepare(PrepareError),
}

impl From<MortalityError> for OpenError {
    // laws: unverified -- wraps mortality error containing foreign metadata and runtime errors
    fn from(source: MortalityError) -> Self {
        Self::InvalidMortality(source)
    }
}

impl From<PrepareError> for OpenError {
    // laws: unverified -- wraps prepare error containing foreign metadata and runtime errors
    fn from(source: PrepareError) -> Self {
        Self::InvalidPrepare(source)
    }
}

impl fmt::Display for OpenError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidMortality(_) => "transaction mortality binding failed",
            Self::InvalidPrepare(_) => "transaction signing metadata preparation failed",
        })
    }
}

impl Error for OpenError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidMortality(source) => Some(source),
            Self::InvalidPrepare(source) => Some(source),
        }
    }
}

/// Why an ordinary `MultiAddress::Id` signed extrinsic is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The signing transaction was already consumed by an earlier terminal encode.
    Closed,
    /// The in-place call or extension bytes do not match the bound transaction.
    InPlaceMismatch,
    /// An in-place part range lies outside the output buffer.
    InvalidPlacement,
    /// The signature is malformed or does not verify over the transaction's signing message.
    InvalidSignature,
    /// The output buffer is shorter than the encoded signed extrinsic.
    OutputTooSmall {
        /// Exact encoded extrinsic length in bytes.
        required: usize,
    },
    /// The in-place staging buffer length does not equal the transaction's explicit extensions.
    StagingMismatch,
    /// The signing payload or encoded extrinsic length overflows.
    TooLarge,
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Closed => f.write_str("signing transaction has already been consumed"),
            Self::InPlaceMismatch => {
                f.write_str("in-place call or extension bytes do not match transaction")
            }
            Self::InvalidPlacement => {
                f.write_str("in-place part range lies outside the output buffer")
            }
            Self::InvalidSignature => {
                f.write_str("signature does not verify over the transaction message")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "signed extrinsic output buffer requires {required} bytes")
            }
            Self::StagingMismatch => {
                f.write_str("in-place staging buffer length does not match extensions")
            }
            Self::TooLarge => f.write_str("signed extrinsic length overflows the encodable bound"),
        }
    }
}

impl Error for EncodeError {}

/// Why a `MultiAddress::Raw` authorization-profile signed extrinsic is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileEncodeError<V> {
    /// The signing transaction was already consumed by an earlier terminal encode.
    Closed,
    /// The in-place call or extension bytes do not match the bound transaction.
    InPlaceMismatch,
    /// Authority resolution or `HashedAccounts` state-proof verification failed.
    InvalidAuthority(AuthorityError),
    /// An in-place part range lies outside the output buffer.
    InvalidPlacement,
    /// The proof metadata's `MultiAddress::Raw` variant failed type validation.
    InvalidRawAddress(PrepareError),
    /// The profile's authorization proof or signature failed verification.
    InvalidVerification(V),
    /// The proof metadata's `MultiAddress` declares no `Raw` variant.
    MissingRawAddress,
    /// The output buffer is shorter than the encoded signed extrinsic.
    OutputTooSmall {
        /// Exact encoded extrinsic length in bytes.
        required: usize,
    },
    /// The in-place staging buffer length does not equal the transaction's explicit extensions.
    StagingMismatch,
    /// The encoded extrinsic length overflows or exceeds `u32::MAX`.
    TooLarge,
}

impl<V> From<AuthorityError> for ProfileEncodeError<V> {
    // laws: unverified -- wraps authority error with foreign types and generic parameter
    fn from(source: AuthorityError) -> Self {
        Self::InvalidAuthority(source)
    }
}

impl<V> From<PrepareError> for ProfileEncodeError<V> {
    // laws: unverified -- wraps prepare error with foreign types and generic parameter
    fn from(source: PrepareError) -> Self {
        Self::InvalidRawAddress(source)
    }
}

impl<V> fmt::Display for ProfileEncodeError<V> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Closed => f.write_str("signing transaction has already been consumed"),
            Self::InPlaceMismatch => {
                f.write_str("in-place call or extension bytes do not match transaction")
            }
            Self::InvalidAuthority(_) => {
                f.write_str("authorization authority resolution or state proof failed")
            }
            Self::InvalidPlacement => {
                f.write_str("in-place part range lies outside the output buffer")
            }
            Self::InvalidRawAddress(_) => {
                f.write_str("metadata MultiAddress::Raw variant failed validation")
            }
            Self::InvalidVerification(_) => {
                f.write_str("authorization proof or signature verification failed")
            }
            Self::MissingRawAddress => f.write_str("metadata MultiAddress declares no Raw variant"),
            Self::OutputTooSmall { required } => {
                write!(f, "signed extrinsic output buffer requires {required} bytes")
            }
            Self::StagingMismatch => {
                f.write_str("in-place staging buffer length does not match extensions")
            }
            Self::TooLarge => f.write_str("signed extrinsic length exceeds the encodable bound"),
        }
    }
}

impl<V: Error + 'static> Error for ProfileEncodeError<V> {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAuthority(source) => Some(source),
            Self::InvalidRawAddress(source) => Some(source),
            Self::InvalidVerification(source) => Some(source),
            Self::Closed
            | Self::InPlaceMismatch
            | Self::InvalidPlacement
            | Self::MissingRawAddress
            | Self::OutputTooSmall { required: _ }
            | Self::StagingMismatch
            | Self::TooLarge => None,
        }
    }
}

/// A retained Subtensor signing transaction bound to its verified metadata proof, signer account,
/// and mortality.
///
/// Opening a [`SigningTransaction`] touches only classical metadata preparation and mortality
/// binding. Authorization-profile terminal encoders live on separate concrete methods so linking
/// classical signing retains zero post-quantum or Hashed v1 code.
#[derive(Debug)]
pub struct SigningTransaction<'tx, 'bytes> {
    /// The verified RFC-0078 proof transaction.
    transaction: &'tx Transaction<'bytes>,
    /// The permanent 32-byte signer account identifier.
    account: [u8; ss58::ACCOUNT_ID_BYTES],
    /// The `MultiAddress::Id` and `MultiSignature` variant tags.
    encoding: SignedEncoding,
    /// Number of call preimage relations in the call.
    relation_count: usize,
    /// Bound mortality (`Immortal` or `Mortal`).
    mortality: Mortality,
    /// Encoded mortal block header bytes (empty for immortal transactions).
    encoded_header: &'tx [u8],
    /// Whether a terminal encoder has already consumed this transaction.
    consumed: bool,
}

impl<'tx> BoundHeader<'tx> {
    /// Returns the authenticated mortal header record.
    #[must_use]
    pub const fn mortal(&self) -> &'tx MortalHeader {
        self.mortal
    }

    /// Returns the encoded header bytes.
    #[must_use]
    pub const fn encoded(&self) -> &'tx [u8] {
        self.encoded
    }

    /// Returns the BLAKE2b-256 hash of the encoded header.
    #[must_use]
    pub const fn block_hash(&self) -> &'tx [u8; HASH_BYTES] {
        &self.mortal.block_hash
    }

    /// Returns the block number (the era's birth).
    #[must_use]
    pub const fn number(&self) -> u64 {
        self.mortal.number
    }

    /// Returns the era's period.
    #[must_use]
    pub const fn period(&self) -> u64 {
        self.mortal.period
    }

    // laws: unverified -- reads leading hash array via core::slice::first_chunk
    /// Returns the parent hash of the bound header.
    #[must_use]
    pub const fn parent_hash(&self) -> Option<&'tx [u8; HASH_BYTES]> {
        MortalHeader::parent_hash(self.encoded)
    }

    // laws: unverified -- reads state root via core::slice::get range
    /// Returns the state root of the bound header.
    #[must_use]
    pub fn state_root(&self) -> Option<[u8; HASH_BYTES]> {
        self.mortal.state_root(self.encoded)
    }

    // laws: unverified -- borrows state root via core::slice::get range
    /// Borrows the state root of the bound header.
    #[must_use]
    pub fn state_root_ref(&self) -> Option<&'tx [u8; HASH_BYTES]> {
        MortalHeader::state_root_ref(self.mortal.digest_offset, self.encoded)
    }

    // laws: unverified -- reads extrinsics root via core::slice::get range
    /// Returns the extrinsics root of the bound header.
    #[must_use]
    pub fn extrinsics_root(&self) -> Option<[u8; HASH_BYTES]> {
        self.mortal.extrinsics_root(self.encoded)
    }

    // laws: unverified -- borrows header digest tail via core::slice::get range
    /// Returns the digest of the bound header.
    #[must_use]
    pub fn digest(&self) -> Option<&'tx [u8]> {
        self.mortal.digest(self.encoded)
    }
}

impl<'tx, 'bytes> SigningTransaction<'tx, 'bytes> {
    // laws: unverified -- opens signing transaction over foreign Transaction and unsized ProofNodes
    /// Opens a retained signing transaction from a verified proof `transaction`, signer `account`,
    /// and mortality inputs (`encoded_header`, `nodes`, and `scratch` for mortal eras, or empty
    /// slices for immortal eras).
    pub fn open<N: ProofNodes<'bytes> + ?Sized>(
        transaction: &'tx Transaction<'bytes>,
        account: &[u8; ss58::ACCOUNT_ID_BYTES],
        encoded_header: &'tx [u8],
        nodes: &N,
        scratch: &mut [u8],
    ) -> Result<Self, OpenError> {
        let prepared = prepare(transaction).map_err(OpenError::InvalidPrepare)?;
        let mortality = bind(transaction.parts(), encoded_header, nodes, scratch)
            .map_err(OpenError::InvalidMortality)?;
        Ok(Self {
            transaction,
            account: *account,
            encoding: prepared.encoding,
            relation_count: prepared.relation_count,
            mortality,
            encoded_header,
            consumed: false,
        })
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns the underlying verified metadata proof transaction.
    #[must_use]
    pub const fn transaction(&self) -> &'tx Transaction<'bytes> {
        self.transaction
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns the bound permanent 32-byte signer account identifier.
    #[must_use]
    pub const fn account(&self) -> &[u8; ss58::ACCOUNT_ID_BYTES] {
        &self.account
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction and SignedEncoding fields
    /// Returns the `MultiAddress::Id` and `MultiSignature` variant tags.
    #[must_use]
    pub const fn encoding(&self) -> SignedEncoding {
        self.encoding
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns the number of call preimage relations found in the call.
    #[must_use]
    pub const fn relation_count(&self) -> usize {
        self.relation_count
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns the bound mortality (`Immortal` or `Mortal`).
    #[must_use]
    pub const fn mortality(&self) -> Mortality {
        self.mortality
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns the encoded mortal block header bytes (empty for immortal transactions).
    #[must_use]
    pub const fn encoded_header(&self) -> &'tx [u8] {
        self.encoded_header
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns the bound mortal block header, or `None` for an immortal transaction.
    #[must_use]
    pub const fn header(&self) -> Option<BoundHeader<'_>> {
        match &self.mortality {
            Mortality::Immortal => None,
            Mortality::Mortal(mortal) => Some(BoundHeader { mortal, encoded: self.encoded_header }),
        }
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns the authenticated state root of the bound mortal header, or `None` for an immortal
    /// transaction.
    #[must_use]
    pub fn state_root(&self) -> Option<[u8; HASH_BYTES]> {
        self.header().and_then(|header| header.state_root())
    }

    /// Borrows the authenticated state root of the bound mortal header, or `None` for an immortal
    /// transaction.
    pub(crate) fn state_root_ref(&self) -> Option<&'tx [u8; HASH_BYTES]> {
        match &self.mortality {
            Mortality::Immortal => None,
            Mortality::Mortal(mortal) => {
                MortalHeader::state_root_ref(mortal.digest_offset, self.encoded_header)
            }
        }
    }

    // laws: unverified -- extracts genesis hash from foreign bittensor_metadata Transaction
    /// Returns the authenticated `CheckGenesis` hash of this transaction.
    pub fn genesis_hash(&self) -> Result<[u8; HASH_BYTES], GenesisError> {
        encoding::genesis_hash(self.transaction.parts())
    }

    // laws: unverified -- assembles foreign bittensor_runtime Payload from foreign Transaction
    /// Returns the signing payload (`call`, `extension`, `implicit`) in payload order.
    #[must_use]
    pub const fn payload(&self) -> Payload<'bytes> {
        Payload {
            call: self.transaction.call(),
            extension: self.transaction.parts().extension(),
            implicit: self.transaction.parts().implicit(),
        }
    }

    // laws: unverified -- holds foreign bittensor_metadata Transaction reference field
    /// Returns whether a terminal encoder has already consumed this signing transaction.
    #[must_use]
    pub const fn is_consumed(&self) -> bool {
        self.consumed
    }

    // laws: unverified -- queries foreign bittensor_metadata Transaction for Raw tag
    /// Lazily resolves the `MultiAddress::Raw` variant tag from the proof metadata, returning
    /// `Ok(None)` when `MultiAddress` declares no `Raw` variant.
    pub fn raw_address_tag(&self) -> Result<Option<u8>, PrepareError> {
        raw_address_tag_of(self.transaction)
    }

    // laws: unverified -- writes signing message through foreign bittensor_runtime message module
    /// Writes the ordinary Substrate signing message (raw up to 256 bytes, else BLAKE2b-256) into
    /// `output` and returns its byte length.
    pub fn write_signing_message(
        &self,
        output: &mut [u8],
    ) -> Result<usize, TransactionMessageError> {
        let payload = self.payload();
        message::write_transaction(&payload, output)
    }

    // laws: unverified -- computes extrinsic length via foreign bittensor_runtime signed module
    /// Returns the exact signed extrinsic length in bytes for an ordinary `MultiAddress::Id`
    /// `scheme`.
    #[must_use]
    pub fn extrinsic_len(&self, scheme: SigningScheme) -> Option<usize> {
        signed::encoded_len(
            scheme,
            self.transaction.parts().extension().len(),
            self.transaction.call().len(),
        )
    }

    // laws: unverified -- computes profile extrinsic length via foreign bittensor_runtime module
    /// Returns the exact signed extrinsic length in bytes for an authorization `profile` carrying
    /// a `MultiAddress::Raw` proof (`106`, `1,669`, `3,179`, or `5,367` bytes).
    #[must_use]
    pub fn extrinsic_len_for_profile(&self, profile: Profile) -> Option<usize> {
        profile_extrinsic_len(
            profile,
            self.transaction.parts().extension().len(),
            self.transaction.call().len(),
        )
    }

    // laws: unverified -- verifies Ed25519 signature and writes extrinsic via foreign crates
    /// Verifies an ordinary Ed25519 signature and writes the `MultiAddress::Id` signed extrinsic
    /// to `output`.
    pub fn encode_ed25519(
        &mut self,
        signature: &[u8; ed25519::SIGNATURE_BYTES],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.encode_ordinary_with(
            MultiSignature::Ed25519(signature),
            |account, message| sign::verify_ed25519(account, signature, message),
            output,
        )
    }

    // laws: unverified -- verifies Ed25519 signature and writes extrinsic in place via foreign crates
    /// Verifies an ordinary Ed25519 signature and writes the `MultiAddress::Id` signed extrinsic
    /// in place into `output`.
    pub fn encode_ed25519_in_place(
        &mut self,
        signature: &[u8; ed25519::SIGNATURE_BYTES],
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.encode_ordinary_in_place_with(
            MultiSignature::Ed25519(signature),
            |account, message| sign::verify_ed25519(account, signature, message),
            parts,
            scratch_staging,
            output,
        )
    }

    // laws: unverified -- verifies sr25519 signature and writes extrinsic via foreign crates
    /// Verifies an ordinary `sr25519` signature and writes the `MultiAddress::Id` signed extrinsic
    /// to `output`.
    pub fn encode_sr25519(
        &mut self,
        signature: &[u8; sr25519::SIGNATURE_BYTES],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.encode_ordinary_with(
            MultiSignature::Sr25519(signature),
            |account, message| sign::verify_sr25519(account, signature, message),
            output,
        )
    }

    // laws: unverified -- verifies sr25519 signature and writes extrinsic in place via foreign crates
    /// Verifies an ordinary `sr25519` signature and writes the `MultiAddress::Id` signed extrinsic
    /// in place into `output`.
    pub fn encode_sr25519_in_place(
        &mut self,
        signature: &[u8; sr25519::SIGNATURE_BYTES],
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.encode_ordinary_in_place_with(
            MultiSignature::Sr25519(signature),
            |account, message| sign::verify_sr25519(account, signature, message),
            parts,
            scratch_staging,
            output,
        )
    }

    // laws: unverified -- verifies ECDSA signature and writes extrinsic via foreign crates
    /// Verifies an ordinary ECDSA signature and writes the `MultiAddress::Id` signed extrinsic to
    /// `output`.
    pub fn encode_ecdsa(
        &mut self,
        signature: &[u8; ecdsa::SIGNATURE_BYTES],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.encode_ordinary_with(
            MultiSignature::Ecdsa(signature),
            |account, message| sign::verify_ecdsa(account, signature, message),
            output,
        )
    }

    // laws: unverified -- verifies ECDSA signature and writes extrinsic in place via foreign crates
    /// Verifies an ordinary ECDSA signature and writes the `MultiAddress::Id` signed extrinsic in
    /// place into `output`.
    pub fn encode_ecdsa_in_place(
        &mut self,
        signature: &[u8; ecdsa::SIGNATURE_BYTES],
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.encode_ordinary_in_place_with(
            MultiSignature::Ecdsa(signature),
            |account, message| sign::verify_ecdsa(account, signature, message),
            parts,
            scratch_staging,
            output,
        )
    }

    // laws: unverified -- verifies Hashed v1 sr25519 proof and writes extrinsic via foreign crates
    /// Verifies a Hashed v1 `sr25519` authorization proof against `authority` and writes the
    /// complete `MultiAddress::Raw` (`106 B` proof + `64 B` `sr25519` signature) signed extrinsic
    /// to `output`.
    pub fn encode_hashed_sr25519(
        &mut self,
        signer_address: hashed::SignerAddressRef<'_>,
        signature: &[u8; hashed::SIGNATURE_BYTES],
        authority: &HashedAuthority<'_, '_>,
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<hashed::VerifyError>> {
        hashed_encode::encode_sr25519(self, signer_address, signature, authority, output)
    }

    // laws: unverified -- verifies Hashed v1 sr25519 proof and writes in place via foreign crates
    /// Verifies a Hashed v1 `sr25519` authorization proof against `authority` and writes the
    /// complete `MultiAddress::Raw` signed extrinsic in place into `output`.
    pub fn encode_hashed_sr25519_in_place(
        &mut self,
        signer_address: hashed::SignerAddressRef<'_>,
        signature: &[u8; hashed::SIGNATURE_BYTES],
        authority: &HashedAuthority<'_, '_>,
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<hashed::VerifyError>> {
        hashed_encode::encode_sr25519_in_place(
            self,
            signer_address,
            signature,
            authority,
            parts,
            scratch_staging,
            output,
        )
    }

    // laws: unverified -- verifies Hashed v1 Ed25519 proof and writes extrinsic via foreign crates
    /// Verifies a Hashed v1 `Ed25519` authorization proof against `authority` and writes the
    /// complete `MultiAddress::Raw` (`106 B` proof + `64 B` `Ed25519` signature) signed extrinsic
    /// to `output`.
    pub fn encode_hashed_ed25519(
        &mut self,
        signer_address: hashed::SignerAddressRef<'_>,
        signature: &[u8; hashed::SIGNATURE_BYTES],
        authority: &HashedAuthority<'_, '_>,
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<hashed::VerifyError>> {
        hashed_encode::encode_ed25519(self, signer_address, signature, authority, output)
    }

    // laws: unverified -- verifies Hashed v1 Ed25519 proof and writes in place via foreign crates
    /// Verifies a Hashed v1 `Ed25519` authorization proof against `authority` and writes the
    /// complete `MultiAddress::Raw` signed extrinsic in place into `output`.
    pub fn encode_hashed_ed25519_in_place(
        &mut self,
        signer_address: hashed::SignerAddressRef<'_>,
        signature: &[u8; hashed::SIGNATURE_BYTES],
        authority: &HashedAuthority<'_, '_>,
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<hashed::VerifyError>> {
        hashed_encode::encode_ed25519_in_place(
            self,
            signer_address,
            signature,
            authority,
            parts,
            scratch_staging,
            output,
        )
    }

    // laws: unverified -- verifies ML-DSA-65 proof and writes extrinsic via foreign crates
    /// Verifies a rotating or fixed ML-DSA-65 authorization proof against `authority` and writes
    /// the complete `MultiAddress::Raw` (`5,367 B` proof + `[0x4D; 64]` Ed25519 carrier) signed
    /// extrinsic to `output`.
    pub fn encode_mldsa65(
        &mut self,
        proof: mldsa::SignerAddressRef<'_>,
        authority: &PqAuthorityInput<'_, '_>,
        scratch: &mut VerifyScratch,
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<mldsa::VerifyError>> {
        mldsa_encode::encode(self, proof, authority, scratch, output)
    }

    // laws: unverified -- verifies ML-DSA-65 proof and writes in place via foreign crates
    /// Verifies a rotating or fixed ML-DSA-65 authorization proof against `authority` and writes
    /// the complete `MultiAddress::Raw` signed extrinsic in place into `output`.
    pub fn encode_mldsa65_in_place(
        &mut self,
        proof: mldsa::SignerAddressRef<'_>,
        authority: &PqAuthorityInput<'_, '_>,
        parts: &InPlaceParts<'_>,
        scratch_verify: &mut VerifyScratch,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<mldsa::VerifyError>> {
        mldsa_encode::encode_in_place(
            self,
            proof,
            authority,
            parts,
            scratch_verify,
            scratch_staging,
            output,
        )
    }

    // laws: unverified -- verifies Falcon-512 proof and writes extrinsic via foreign crates
    /// Verifies a rotating or fixed Falcon-512 authorization proof against `authority` and writes
    /// the complete `MultiAddress::Raw` (`1,669 B` proof + `[0x4D; 64]` Ed25519 carrier) signed
    /// extrinsic to `output`.
    pub fn encode_falcon512(
        &mut self,
        proof: falcon::SignerAddress512Ref<'_>,
        authority: &PqAuthorityInput<'_, '_>,
        scratch: &mut VerifyScratch512,
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<falcon::VerifyError>> {
        falcon_encode::encode_512(self, proof, authority, scratch, output)
    }

    // laws: unverified -- verifies Falcon-512 proof and writes in place via foreign crates
    /// Verifies a rotating or fixed Falcon-512 authorization proof against `authority` and writes
    /// the complete `MultiAddress::Raw` signed extrinsic in place into `output`.
    pub fn encode_falcon512_in_place(
        &mut self,
        proof: falcon::SignerAddress512Ref<'_>,
        authority: &PqAuthorityInput<'_, '_>,
        parts: &InPlaceParts<'_>,
        scratch_verify: &mut VerifyScratch512,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<falcon::VerifyError>> {
        falcon_encode::encode_512_in_place(
            self,
            proof,
            authority,
            parts,
            scratch_verify,
            scratch_staging,
            output,
        )
    }

    // laws: unverified -- verifies Falcon-1024 proof and writes extrinsic via foreign crates
    /// Verifies a rotating or fixed Falcon-1024 authorization proof against `authority` and writes
    /// the complete `MultiAddress::Raw` (`3,179 B` proof + `[0x4D; 64]` Ed25519 carrier) signed
    /// extrinsic to `output`.
    pub fn encode_falcon1024(
        &mut self,
        proof: falcon::SignerAddress1024Ref<'_>,
        authority: &PqAuthorityInput<'_, '_>,
        scratch: &mut VerifyScratch1024,
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<falcon::VerifyError>> {
        falcon_encode::encode_1024(self, proof, authority, scratch, output)
    }

    // laws: unverified -- verifies Falcon-1024 proof and writes in place via foreign crates
    /// Verifies a rotating or fixed Falcon-1024 authorization proof against `authority` and writes
    /// the complete `MultiAddress::Raw` signed extrinsic in place into `output`.
    pub fn encode_falcon1024_in_place(
        &mut self,
        proof: falcon::SignerAddress1024Ref<'_>,
        authority: &PqAuthorityInput<'_, '_>,
        parts: &InPlaceParts<'_>,
        scratch_verify: &mut VerifyScratch1024,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<falcon::VerifyError>> {
        falcon_encode::encode_1024_in_place(
            self,
            proof,
            authority,
            parts,
            scratch_verify,
            scratch_staging,
            output,
        )
    }

    /// Writes a verified post-quantum `MultiAddress::Raw` proof with the fixed Ed25519 carrier
    /// signature to `output` and marks `self` consumed.
    pub(crate) fn write_carrier_ordinary<V>(
        &mut self,
        raw_tag: u8,
        proof_bytes: &[u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<V>> {
        let signer = AddressSigner {
            address_tag: raw_tag,
            address: Address::Raw(proof_bytes),
            signature_tag: self.encoding.ed25519,
            signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
        };
        self.write_raw_ordinary(&signer, output)
    }

    /// Writes a verified post-quantum `MultiAddress::Raw` proof with the fixed Ed25519 carrier
    /// signature in place into `output` and marks `self` consumed.
    pub(crate) fn write_carrier_in_place<V>(
        &mut self,
        raw_tag: u8,
        proof_bytes: &[u8],
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<V>> {
        let signer = AddressSigner {
            address_tag: raw_tag,
            address: Address::Raw(proof_bytes),
            signature_tag: self.encoding.ed25519,
            signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
        };
        self.write_raw_in_place(&signer, parts, scratch_staging, output)
    }

    /// Shared ordinary `MultiAddress::Id` verification and write body parameterized by the
    /// concrete single-scheme verifier `check`.
    fn encode_ordinary_with<
        F: FnOnce(&[u8; ss58::ACCOUNT_ID_BYTES], &[u8]) -> Result<bool, VerifyError>,
    >(
        &mut self,
        signature: MultiSignature<'_>,
        check: F,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        if self.consumed {
            return Err(EncodeError::Closed);
        }
        let scheme = signature.scheme();
        let required = self.extrinsic_len(scheme).ok_or(EncodeError::TooLarge)?;
        if output.len() < required {
            return Err(EncodeError::OutputTooSmall { required });
        }
        let payload = self.payload();
        verify_with(&payload, |message| check(&self.account, message))
            .map_err(signing_to_encode)?;
        let signer = Signer {
            address_tag: self.encoding.address,
            account_id: &self.account,
            signature_tag: self.encoding.signature_tag(scheme),
            signature,
        };
        let written = signed::write_parts(
            &signer,
            self.transaction.parts().extension(),
            self.transaction.call(),
            output,
        )
        .map_err(parts_to_encode)?;
        self.consumed = true;
        Ok(written)
    }

    /// Shared ordinary `MultiAddress::Id` verification and in-place write body parameterized by
    /// the concrete single-scheme verifier `check`.
    fn encode_ordinary_in_place_with<
        F: FnOnce(&[u8; ss58::ACCOUNT_ID_BYTES], &[u8]) -> Result<bool, VerifyError>,
    >(
        &mut self,
        signature: MultiSignature<'_>,
        check: F,
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        if self.consumed {
            return Err(EncodeError::Closed);
        }
        let scheme = signature.scheme();
        let required = self.extrinsic_len(scheme).ok_or(EncodeError::TooLarge)?;
        if output.len() < required {
            return Err(EncodeError::OutputTooSmall { required });
        }
        let _: usize = self.checked_in_place_len(parts, scratch_staging.len(), output)?;
        let payload = self.payload();
        verify_with(&payload, |message| check(&self.account, message))
            .map_err(signing_to_encode)?;
        let signer = Signer {
            address_tag: self.encoding.address,
            account_id: &self.account,
            signature_tag: self.encoding.signature_tag(scheme),
            signature,
        };
        let written = in_place::write_constructed(
            &signer,
            &parts.extension,
            &parts.call,
            scratch_staging,
            output,
        )
        .map_err(in_place_to_encode)?;
        self.consumed = true;
        Ok(written)
    }

    /// Validates single-use state, lazily resolves `MultiAddress::Raw`, and checks output
    /// capacity before an authorization-profile ordinary write.
    fn prepare_raw_ordinary<V>(
        &self,
        raw_len: usize,
        scheme: SigningScheme,
        output_len: usize,
    ) -> Result<u8, ProfileEncodeError<V>> {
        if self.consumed {
            return Err(ProfileEncodeError::Closed);
        }
        let raw_tag = self.resolve_raw_tag()?;
        let required = signed::encoded_len_with_raw_address(
            raw_len,
            scheme,
            self.transaction.parts().extension().len(),
            self.transaction.call().len(),
        )
        .ok_or(ProfileEncodeError::TooLarge)?;
        if output_len < required {
            return Err(ProfileEncodeError::OutputTooSmall { required });
        }
        Ok(raw_tag)
    }

    /// Validates single-use state, lazily resolves `MultiAddress::Raw`, and checks output
    /// capacity and in-place buffers before an authorization-profile in-place write.
    fn prepare_raw_in_place<V>(
        &self,
        raw_len: usize,
        scheme: SigningScheme,
        parts: &InPlaceParts<'_>,
        staging_len: usize,
        output: &[u8],
    ) -> Result<u8, ProfileEncodeError<V>> {
        let raw_tag = self.prepare_raw_ordinary(raw_len, scheme, output.len())?;
        let _: usize =
            self.checked_in_place_len(parts, staging_len, output).map_err(encode_to_profile)?;
        Ok(raw_tag)
    }

    /// Lazily resolves the `MultiAddress::Raw` tag, failing closed when the variant is absent.
    fn resolve_raw_tag<V>(&self) -> Result<u8, ProfileEncodeError<V>> {
        let maybe_tag =
            raw_address_tag_of(self.transaction).map_err(ProfileEncodeError::InvalidRawAddress)?;
        maybe_tag.ok_or(ProfileEncodeError::MissingRawAddress)
    }

    /// Writes a verified `Address::Raw` signed extrinsic to `output` and marks `self` consumed.
    fn write_raw_ordinary<V>(
        &mut self,
        signer: &AddressSigner<'_>,
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<V>> {
        let written = signed::write_address_parts(
            signer,
            self.transaction.parts().extension(),
            self.transaction.call(),
            output,
        )
        .map_err(parts_to_profile)?;
        self.consumed = true;
        Ok(written)
    }

    /// Writes a verified `Address::Raw` signed extrinsic in place into `output` and marks `self`
    /// consumed.
    fn write_raw_in_place<V>(
        &mut self,
        signer: &AddressSigner<'_>,
        parts: &InPlaceParts<'_>,
        scratch_staging: &mut [u8],
        output: &mut [u8],
    ) -> Result<usize, ProfileEncodeError<V>> {
        let written = in_place::write_constructed_address(
            signer,
            &parts.extension,
            &parts.call,
            scratch_staging,
            output,
        )
        .map_err(in_place_to_profile)?;
        self.consumed = true;
        Ok(written)
    }

    /// Checks that `staging_len` and `parts` lie within `output` and match the transaction's
    /// authenticated extension and call bytes before any buffer mutation occurs, returning the
    /// verified combined extension and call length.
    fn checked_in_place_len(
        &self,
        parts: &InPlaceParts<'_>,
        staging_len: usize,
        output: &[u8],
    ) -> Result<usize, EncodeError> {
        let extension = self.transaction.parts().extension();
        if staging_len != extension.len() {
            return Err(EncodeError::StagingMismatch);
        }
        let ext_len = checked_placed_len(&parts.extension, output, extension)?;
        let call_len = checked_placed_len(&parts.call, output, self.transaction.call())?;
        ext_len.checked_add(call_len).ok_or(EncodeError::TooLarge)
    }
}

/// A Substrate header up to its digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DecodedHeader {
    /// The block number.
    number: u64,
    /// The state root.
    state_root: [u8; HASH_BYTES],
    /// The offset of the digest.
    digest_offset: usize,
}

impl MortalHeader {
    // laws: unverified -- reads leading hash array via core::slice::first_chunk
    /// Returns the parent hash of `encoded`.
    #[must_use]
    pub const fn parent_hash(encoded: &[u8]) -> Option<&[u8; HASH_BYTES]> {
        encoded.first_chunk::<HASH_BYTES>()
    }

    // laws: unverified -- reads state root via core::slice::get range
    /// Borrows the state root of `encoded` using only `digest_offset`.
    #[must_use]
    pub fn state_root_ref(digest_offset: usize, encoded: &[u8]) -> Option<&[u8; HASH_BYTES]> {
        Self::hash_before_ref(digest_offset, encoded, STATE_ROOT_DISTANCE)
    }

    // laws: unverified -- reads extrinsics root via core::slice::get range
    /// Borrows the extrinsics root of `encoded` using only `digest_offset`.
    #[must_use]
    pub fn extrinsics_root_ref(digest_offset: usize, encoded: &[u8]) -> Option<&[u8; HASH_BYTES]> {
        Self::hash_before_ref(digest_offset, encoded, 1)
    }

    // laws: unverified -- borrows header digest tail via core::slice::get range
    /// Returns the digest of `encoded`, the header bound to this record.
    #[must_use]
    pub fn digest<'bytes>(&self, encoded: &'bytes [u8]) -> Option<&'bytes [u8]> {
        encoded.get(self.digest_offset..)
    }

    // laws: unverified -- reads state root via core::slice::get range
    /// Returns the state root of `encoded`.
    #[must_use]
    pub fn state_root(&self, encoded: &[u8]) -> Option<[u8; HASH_BYTES]> {
        Self::state_root_ref(self.digest_offset, encoded).copied()
    }

    // laws: unverified -- reads extrinsics root via core::slice::get range
    /// Returns the extrinsics root of `encoded`.
    #[must_use]
    pub fn extrinsics_root(&self, encoded: &[u8]) -> Option<[u8; HASH_BYTES]> {
        Self::extrinsics_root_ref(self.digest_offset, encoded).copied()
    }

    /// Borrows the hash that starts `count` hashes before the digest.
    fn hash_before_ref(
        digest_offset: usize,
        encoded: &[u8],
        count: usize,
    ) -> Option<&[u8; HASH_BYTES]> {
        let start = digest_offset.checked_sub(count.checked_mul(HASH_BYTES)?)?;
        encoded.get(start..)?.first_chunk::<HASH_BYTES>()
    }
}

// laws: unverified -- inspects foreign bittensor_metadata Transaction and counts preimages
/// Returns the tags and the preimage relations a transaction is signed with, once its
/// extrinsic version is 4.
pub fn prepare(transaction: &Transaction<'_>) -> Result<Prepared, PrepareError> {
    let view = transaction.parts().view();
    let extrinsic = view.extrinsic();
    if extrinsic.version != EXTRINSIC_VERSION {
        return Err(PrepareError::UnsupportedExtrinsicVersion);
    }
    let address = view.type_id(extrinsic.address_ty).map_err(PrepareError::InvalidType)?;
    let signature = view.type_id(extrinsic.signature_ty).map_err(PrepareError::InvalidType)?;
    let encoding =
        encoding::signed(view, address, signature).map_err(PrepareError::InvalidEncoding)?;
    let relation_count =
        call_preimage::count(transaction).map_err(PrepareError::InvalidRelations)?;
    Ok(Prepared { encoding, relation_count })
}

// laws: unverified -- inspects foreign bittensor_metadata Transaction for Raw address tag
/// Lazily resolves the `MultiAddress::Raw` variant tag of `transaction`, returning `Ok(None)`
/// when the runtime's `MultiAddress` declares no `Raw` variant.
pub fn raw_address_tag_of(transaction: &Transaction<'_>) -> Result<Option<u8>, PrepareError> {
    let view = transaction.parts().view();
    let extrinsic = view.extrinsic();
    if extrinsic.version != EXTRINSIC_VERSION {
        return Err(PrepareError::UnsupportedExtrinsicVersion);
    }
    let address = view.type_id(extrinsic.address_ty).map_err(PrepareError::InvalidType)?;
    encoding::raw_address_tag_of(view, address).map_err(PrepareError::InvalidEncoding)
}

// laws: unverified -- computes encoded length via foreign bittensor_runtime signed module
/// Returns the exact signed extrinsic length in bytes for an authorization `profile` with
/// `extension_len` bytes of explicit extensions and a `call_len`-byte call.
///
/// # Errors
///
/// `None` when the length overflows or the inner length exceeds `u32::MAX`.
#[must_use]
pub fn profile_extrinsic_len(
    profile: Profile,
    extension_len: usize,
    call_len: usize,
) -> Option<usize> {
    let scheme = match profile {
        Profile::HashedSr25519 => SigningScheme::Sr25519,
        Profile::HashedEd25519
        | Profile::MlDsa65Rotating
        | Profile::MlDsa65Fixed
        | Profile::Falcon512Rotating
        | Profile::Falcon512Fixed
        | Profile::Falcon1024Rotating
        | Profile::Falcon1024Fixed => SigningScheme::Ed25519,
    };
    signed::encoded_len_with_raw_address(profile.proof_bytes(), scheme, extension_len, call_len)
}

// laws: unverified -- validates mortality extension in foreign bittensor_metadata Parts
/// Reads the era of `parts` and checks the types of its mortality extension.
pub fn decode_mortality<'bytes>(
    parts: &Parts<'bytes>,
) -> Result<DecodedMortality<'bytes>, MortalityError> {
    let view = parts.view();
    let extension = parts
        .extension_by_identifier(CHECK_MORTALITY)
        .map_err(MortalityError::InvalidProof)?
        .ok_or(MortalityError::Malformed)?;
    schema::require_path(view, extension.explicit_type_id, &CHECK_MORTALITY_PATH)
        .map_err(MortalityError::InvalidType)?;
    let era_type = schema::require_single_unnamed_field(view, extension.explicit_type_id)
        .map_err(MortalityError::InvalidType)?;
    schema::require_path(view, era_type, &ERA_PATH).map_err(MortalityError::InvalidType)?;
    schema::require_h256(view, extension.implicit_type_id).map_err(MortalityError::InvalidType)?;
    let Ok((decoded, consumed)) = era::decode(extension.explicit) else {
        return Err(MortalityError::Malformed);
    };
    if consumed != extension.explicit.len() || extension.implicit.len() != HASH_BYTES {
        return Err(MortalityError::Malformed);
    }
    let TypeDef::Variant(variants) = view.resolve(era_type).map_err(query_schema)?.type_def else {
        return Err(MortalityError::MetadataMismatch);
    };
    let tag = extension.explicit.first().copied().ok_or(MortalityError::Malformed)?;
    let variant =
        variants.by_index(tag).map_err(unreadable)?.ok_or(MortalityError::MetadataMismatch)?;
    match decoded {
        Era::Immortal => {
            if variant.name != IMMORTAL || !variant.fields.is_empty() {
                return Err(MortalityError::MetadataMismatch);
            }
        }
        Era::Mortal(_) => {
            if !mortal_name_is(variant.name, tag) || variant.fields.len() != 1 {
                return Err(MortalityError::MetadataMismatch);
            }
            let mut fields = variant.fields.iter();
            let field =
                fields.next().ok_or(MortalityError::MetadataMismatch)?.map_err(unreadable)?;
            let extra = fields.next().transpose().map_err(unreadable)?;
            if field.name.is_some() || extra.is_some() {
                return Err(MortalityError::MetadataMismatch);
            }
            schema::require_primitive(view, field.ty, Primitive::U8)
                .map_err(MortalityError::InvalidType)?;
        }
    }
    Ok(DecodedMortality { era: decoded, implicit: extension.implicit })
}

// laws: unverified -- binds mortality over foreign Parts and generic unsized ProofNodes
/// Binds the mortality of `parts`.
///
/// An immortal era is bound to the genesis hash, with no header and no proof nodes; a mortal era
/// to `encoded_header` and the runtime upgrade `nodes` prove, indexed in `scratch`.
// reason: keeps 44-byte `DecodedHeader` and `ProofIndex` out of C `signing_transaction_init`'s
// stack frame alongside `bind_preimages` on Cortex-M33 (PR1/PR2).
#[inline(never)]
pub fn bind<'bytes, N: ProofNodes<'bytes> + ?Sized>(
    parts: &Parts<'bytes>,
    encoded_header: &[u8],
    nodes: &N,
    scratch: &mut [u8],
) -> Result<Mortality, MortalityError> {
    let decoded = decode_mortality(parts)?;
    match decoded.era {
        Era::Immortal => {
            if !encoded_header.is_empty() || nodes.count() != 0 {
                return Err(MortalityError::InvalidInput);
            }
            let genesis = encoding::genesis_hash(parts).map_err(MortalityError::InvalidGenesis)?;
            if genesis.as_slice() != decoded.implicit {
                return Err(MortalityError::GenesisHashMismatch);
            }
            Ok(Mortality::Immortal)
        }
        Era::Mortal(_) => {
            let index =
                ProofIndex::try_new(nodes, scratch).map_err(MortalityError::InvalidIndex)?;
            let header = validate_header(parts.view().info(), &decoded, encoded_header, &index)
                .map_err(MortalityError::InvalidHeader)?;
            Ok(Mortality::Mortal(header))
        }
    }
}

// laws: unverified -- validates header and trie proof via generic unsized Lookup parameter
/// Binds `encoded_header` to the mortal era `mortality`: its hash is the era's block hash, its
/// number the era's birth, and `proof` shows its state running the runtime `info` names.
pub fn validate_header<'bytes, L: Lookup<'bytes> + ?Sized>(
    info: &DigestFields<'_>,
    mortality: &DecodedMortality<'_>,
    encoded_header: &[u8],
    proof: &L,
) -> Result<MortalHeader, HeaderError> {
    if mortality.era == Era::Immortal {
        return Err(HeaderError::Malformed);
    }
    let header = decode_header(encoded_header)?;
    let mut block_hash = [0_u8; HASH_BYTES];
    hash::blake2_256_public(encoded_header, &mut block_hash);
    if block_hash.as_slice() != mortality.implicit {
        return Err(HeaderError::BlockHashMismatch);
    }
    let birth = mortality.era.birth(header.number).map_err(malformed)?;
    if birth.birth != header.number {
        return Err(HeaderError::EraBirthMismatch);
    }
    let encoded = storage_value::lookup(&header.state_root, &LAST_RUNTIME_UPGRADE, proof)
        .map_err(HeaderError::InvalidUpgrade)?;
    let _: u32 = decode_last_runtime_upgrade(encoded, info)?;
    Ok(MortalHeader {
        block_hash,
        digest_offset: header.digest_offset,
        number: header.number,
        period: birth.period,
    })
}

// laws: unverified -- invokes generic verification callback over wiped signing message buffer
/// Requires the signature `check` judges to sign the transaction payload of `payload`.
///
/// `check` receives the signing message, which is wiped after use; a check of one scheme links
/// only that scheme's verifier.
pub fn verify_with<F: FnOnce(&[u8]) -> Result<bool, VerifyError>>(
    payload: &Payload<'_>,
    check: F,
) -> Result<(), SigningError> {
    let mut buffer = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    let verified = match message::write_transaction_fixed(payload, &mut buffer) {
        Some(signed) => check(signed),
        None => {
            wipe::bytes(&mut buffer);
            return Err(SigningError::TooLarge);
        }
    };
    wipe::bytes(&mut buffer);
    match verified {
        Ok(true) => Ok(()),
        Ok(false) | Err(_) => Err(SigningError::InvalidSignature),
    }
}

/// Returns whether `name` is `Mortal` followed by `tag` in decimal without a leading zero.
fn mortal_name_is(name: &[u8], tag: u8) -> bool {
    if !MORTAL_NAMES.contains(&name.len()) {
        return false;
    }
    let Some(digits) = name.strip_prefix(MORTAL) else { return false };
    if digits.first() == Some(&b'0') {
        return false;
    }
    let mut value: u16 = 0;
    for &digit in digits {
        if !digit.is_ascii_digit() {
            return false;
        }
        value = value.saturating_mul(DECIMAL).saturating_add(u16::from(digit.wrapping_sub(b'0')));
    }
    value == u16::from(tag)
}

/// Reads a Substrate header up to its digest, whose items are complete and canonical.
fn decode_header(encoded: &[u8]) -> Result<DecodedHeader, HeaderError> {
    let (_parent, rest) = take::<HASH_BYTES>(encoded)?;
    let (number, rest) = compact::decode::<u32>(rest).map_err(malformed)?;
    let (state_root, rest) = take::<HASH_BYTES>(rest)?;
    let (_extrinsics_root, rest) = take::<HASH_BYTES>(rest)?;
    let digest_offset = encoded.len().saturating_sub(rest.len());
    let (log_count, mut input) = sequence::decode_length(rest).map_err(malformed)?;
    for _ in 0..log_count {
        let (&tag, after_tag) = input.split_first().ok_or(HeaderError::Malformed)?;
        input = match tag {
            DIGEST_OTHER => bytes_after(after_tag)?,
            engine if DIGEST_ENGINE.contains(&engine) => {
                bytes_after(take::<ENGINE_ID_BYTES>(after_tag)?.1)?
            }
            DIGEST_RUNTIME_ENVIRONMENT_UPDATED => after_tag,
            _ => return Err(HeaderError::Malformed),
        };
    }
    if !input.is_empty() {
        return Err(HeaderError::Malformed);
    }
    Ok(DecodedHeader { number: u64::from(number), state_root: *state_root, digest_offset })
}

/// Splits `N` bytes from the front of `input`.
fn take<const N: usize>(input: &[u8]) -> Result<(&[u8; N], &[u8]), HeaderError> {
    input.split_first_chunk::<N>().ok_or(HeaderError::Malformed)
}

/// Returns what follows the byte sequence that starts `input`.
fn bytes_after(input: &[u8]) -> Result<&[u8], HeaderError> {
    sequence::decode_bytes(input).map(|(_, rest)| rest).map_err(malformed)
}

/// Returns the spec version of the encoded `LastRuntimeUpgradeInfo` once it names the runtime
/// `info` names.
fn decode_last_runtime_upgrade(
    encoded: &[u8],
    info: &DigestFields<'_>,
) -> Result<u32, HeaderError> {
    let (spec_version, rest) = compact::decode::<u32>(encoded).map_err(malformed)?;
    let (spec_name, rest) = sequence::decode_str(rest).map_err(malformed)?;
    if !rest.is_empty() {
        return Err(HeaderError::Malformed);
    }
    if spec_version != info.spec_version || spec_name.as_bytes() != info.spec_name {
        return Err(HeaderError::MetadataMismatch);
    }
    Ok(spec_version)
}

/// The header error of bytes that do not decode.
fn malformed<E>(_: E) -> HeaderError {
    HeaderError::Malformed
}

/// The mortality error of an unreadable variant or field list.
const fn unreadable(_: ViewError) -> MortalityError {
    MortalityError::InvalidType(SchemaError::Malformed)
}

/// The mortality error of a type lookup.
const fn query_schema(failure: QueryError) -> MortalityError {
    MortalityError::InvalidType(match failure {
        QueryError::Malformed => SchemaError::Malformed,
        QueryError::UnknownType => SchemaError::UnknownType,
    })
}

/// Verifies that `placed`'s `within` range lies inside `output` and its assembled bytes equal
/// `expected`, returning `expected.len()`.
fn checked_placed_len(
    placed: &Placed<'_>,
    output: &[u8],
    expected: &[u8],
) -> Result<usize, EncodeError> {
    if placed.within.start > placed.within.end || placed.within.end > output.len() {
        return Err(EncodeError::InvalidPlacement);
    }
    let Some(inside) = output.get(placed.within.clone()) else {
        return Err(EncodeError::InvalidPlacement);
    };
    let Some((head, rest)) = expected.split_at_checked(placed.before.len()) else {
        return Err(EncodeError::InPlaceMismatch);
    };
    let Some((middle, tail)) = rest.split_at_checked(inside.len()) else {
        return Err(EncodeError::InPlaceMismatch);
    };
    if head != placed.before || middle != inside || tail != placed.after {
        return Err(EncodeError::InPlaceMismatch);
    }
    Ok(expected.len())
}

/// Maps a classical [`SigningError`] to an ordinary [`EncodeError`].
const fn signing_to_encode(failure: SigningError) -> EncodeError {
    match failure {
        SigningError::InvalidSignature => EncodeError::InvalidSignature,
        SigningError::TooLarge => EncodeError::TooLarge,
    }
}

/// Maps a [`PartsError`] to an ordinary [`EncodeError`].
const fn parts_to_encode(failure: PartsError) -> EncodeError {
    match failure {
        PartsError::OutputTooSmall { required } => EncodeError::OutputTooSmall { required },
        PartsError::TooLarge => EncodeError::TooLarge,
    }
}

/// Maps an [`InPlaceError`] to an ordinary [`EncodeError`].
const fn in_place_to_encode(failure: InPlaceError) -> EncodeError {
    match failure {
        InPlaceError::OutputTooSmall { required } => EncodeError::OutputTooSmall { required },
        InPlaceError::OutsideOutput => EncodeError::InvalidPlacement,
        InPlaceError::StagingMismatch => EncodeError::StagingMismatch,
        InPlaceError::TooLarge => EncodeError::TooLarge,
    }
}

/// Maps an ordinary in-place validation [`EncodeError`] to a [`ProfileEncodeError`].
const fn encode_to_profile<V>(failure: EncodeError) -> ProfileEncodeError<V> {
    match failure {
        EncodeError::Closed => ProfileEncodeError::Closed,
        EncodeError::InPlaceMismatch => ProfileEncodeError::InPlaceMismatch,
        EncodeError::InvalidPlacement => ProfileEncodeError::InvalidPlacement,
        EncodeError::OutputTooSmall { required } => ProfileEncodeError::OutputTooSmall { required },
        EncodeError::StagingMismatch => ProfileEncodeError::StagingMismatch,
        EncodeError::InvalidSignature | EncodeError::TooLarge => ProfileEncodeError::TooLarge,
    }
}

/// Maps a [`PartsError`] to a [`ProfileEncodeError`].
const fn parts_to_profile<V>(failure: PartsError) -> ProfileEncodeError<V> {
    match failure {
        PartsError::OutputTooSmall { required } => ProfileEncodeError::OutputTooSmall { required },
        PartsError::TooLarge => ProfileEncodeError::TooLarge,
    }
}

/// Maps an [`InPlaceError`] to a [`ProfileEncodeError`].
const fn in_place_to_profile<V>(failure: InPlaceError) -> ProfileEncodeError<V> {
    match failure {
        InPlaceError::OutputTooSmall { required } => {
            ProfileEncodeError::OutputTooSmall { required }
        }
        InPlaceError::OutsideOutput => ProfileEncodeError::InvalidPlacement,
        InPlaceError::StagingMismatch => ProfileEncodeError::StagingMismatch,
        InPlaceError::TooLarge => ProfileEncodeError::TooLarge,
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;

    /// A header's parent hash, number zero, state root and extrinsics root.
    const PREFIX: [u8; 97] = [0; 97];

    /// The runtime identity the upgrade test binds.
    fn info() -> DigestFields<'static> {
        DigestFields {
            spec_version: 452,
            spec_name: b"node-subtensor",
            base58_prefix: 42,
            decimals: 9,
            token_symbol: b"TAO",
        }
    }

    /// `PREFIX` followed by `digest`.
    fn header(digest: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::from(PREFIX);
        encoded.extend_from_slice(digest);
        encoded
    }

    #[test]
    fn substrate_header_digest_variants_require_canonical_complete_bytes() {
        let digests: [&[u8]; 7] = [
            &[0],
            &[4, 0, 4, 0xFF],
            &[4, 4, b'B', b'A', b'B', b'E', 4, 0xFF],
            &[4, 5, b'B', b'A', b'B', b'E', 4, 0xFF],
            &[4, 6, b'B', b'A', b'B', b'E', 4, 0xFF],
            &[4, 8],
            &[8, 0, 0, 8],
        ];
        for digest in digests {
            let encoded = header(digest);
            let decoded = decode_header(&encoded).unwrap();
            assert_eq!(decoded.number, 0);
            assert_eq!(decoded.digest_offset, PREFIX.len());
            for length in 0..encoded.len() {
                assert_eq!(decode_header(&encoded[..length]), Err(HeaderError::Malformed));
            }
            let mut trailing = encoded.clone();
            trailing.push(0);
            assert_eq!(decode_header(&trailing), Err(HeaderError::Malformed));
        }
        let mut unknown = header(&[4, 0]);
        for tag in 0..=u8::MAX {
            if matches!(tag, 0 | 4..=6 | 8) {
                continue;
            }
            *unknown.last_mut().unwrap() = tag;
            assert_eq!(decode_header(&unknown), Err(HeaderError::Malformed));
        }
        assert_eq!(decode_header(&header(&[1, 0])), Err(HeaderError::Malformed));
        let mut too_large = Vec::from([0_u8; 32]);
        too_large.extend_from_slice(&[7, 0, 0, 0, 0, 1]);
        too_large.extend_from_slice(&[0; 64]);
        too_large.push(0);
        assert_eq!(decode_header(&too_large), Err(HeaderError::Malformed));
    }

    #[test]
    fn last_runtime_upgrade_info_requires_canonical_complete_runtime_identity() {
        let mut encoded = Vec::from([0x11_u8, 0x07, 0x38]);
        encoded.extend_from_slice(b"node-subtensor");
        assert_eq!(decode_last_runtime_upgrade(&encoded, &info()), Ok(452));
        for length in 0..encoded.len() {
            assert_eq!(
                decode_last_runtime_upgrade(&encoded[..length], &info()),
                Err(HeaderError::Malformed)
            );
        }
        let mut trailing = encoded.clone();
        trailing.push(0);
        assert_eq!(decode_last_runtime_upgrade(&trailing, &info()), Err(HeaderError::Malformed));
        let mut changed = encoded.clone();
        changed[0] = 0x15;
        assert_eq!(
            decode_last_runtime_upgrade(&changed, &info()),
            Err(HeaderError::MetadataMismatch)
        );
        changed = encoded.clone();
        changed[3] = b'N';
        assert_eq!(
            decode_last_runtime_upgrade(&changed, &info()),
            Err(HeaderError::MetadataMismatch)
        );
        changed[3] = 0xFF;
        assert_eq!(decode_last_runtime_upgrade(&changed, &info()), Err(HeaderError::Malformed));
    }

    #[test]
    fn a_mortal_name_is_its_index_in_decimal_without_a_leading_zero() {
        for tag in 1..=u8::MAX {
            let mut name = Vec::from(MORTAL);
            let digits = alloc::format!("{tag}");
            name.extend_from_slice(digits.as_bytes());
            assert!(mortal_name_is(&name, tag), "{tag}");
            assert!(!mortal_name_is(&name, tag.wrapping_add(1)), "{tag}");
        }
        for name in
            [&b"Mortal"[..], b"Mortal01", b"Mortal1000", b"Mortalx", b"mortal1", b"Mortal1a"]
        {
            for tag in 0..=u8::MAX {
                assert!(!mortal_name_is(name, tag));
            }
        }
    }

    #[test]
    fn a_header_record_reads_its_roots_and_digest() {
        let mut encoded = Vec::new();
        encoded.extend_from_slice(&[1; 32]);
        encoded.push(0);
        encoded.extend_from_slice(&[2; 32]);
        encoded.extend_from_slice(&[3; 32]);
        encoded.extend_from_slice(&[4, 8]);
        let decoded = decode_header(&encoded).unwrap();
        let record = MortalHeader {
            block_hash: [0; HASH_BYTES],
            digest_offset: decoded.digest_offset,
            number: decoded.number,
            period: 4,
        };
        assert_eq!(MortalHeader::parent_hash(&encoded), Some(&[1; 32]));
        assert_eq!(record.state_root(&encoded), Some([2; 32]));
        assert_eq!(record.extrinsics_root(&encoded), Some([3; 32]));
        assert_eq!(record.digest(&encoded), Some(&[4_u8, 8][..]));
        assert_eq!(decoded.state_root, [2; 32]);
    }
}
