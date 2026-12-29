//! Hashed v1 rotating classical authorization (`sr25519` and `Ed25519`), commitments,
//! deterministic per-generation key derivation, and proof construction and verification.
//!
//! Spec: `subtensor-hashed` (`VERSION = 1`, `Descriptor = 34 B`, `SignerAddress = 106 B`,
//! `Proof = 136 B`, `HKDF-SHA256` per-generation derivation).

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::hkdf::HkdfSha256;
use bittensor_crypto::{ed25519, sr25519, ss58, wipe};
use bittensor_runtime::extrinsic;
use bittensor_runtime::message::{FeedError, Payload};

use crate::authorization::{DerivedSeed, MasterSeed, pq_descriptor};

/// Wire version of Hashed v1 descriptors and signer addresses.
pub const VERSION: u8 = 1;

/// Bytes of an encoded Hashed v1 descriptor: `version(1) || scheme(1) || initial_commitment(32)`.
pub const DESCRIPTOR_BYTES: usize = 34;

/// Bytes of an encoded Hashed v1 `SignerAddress` carried in `MultiAddress::Raw`.
pub const SIGNER_ADDRESS_BYTES: usize = 106;

/// Bytes of an encoded Hashed v1 SDK `Proof`:
/// `generation(8) || public_key(32) || next_commitment(32) || signature(64)`.
pub const PROOF_BYTES: usize = 136;

/// Bytes of a Hashed v1 key commitment.
pub const COMMITMENT_BYTES: usize = 32;

/// Bytes of a Hashed v1 public key (`sr25519` or `Ed25519`).
pub const PUBLIC_KEY_BYTES: usize = 32;

/// Bytes of a Hashed v1 signature (`sr25519` or `Ed25519`).
pub const SIGNATURE_BYTES: usize = 64;

/// Wire scheme tag for `sr25519`.
pub const SR25519_SCHEME_TAG: u8 = 1;

/// Wire scheme tag for `Ed25519`.
pub const ED25519_SCHEME_TAG: u8 = 3;

/// Domain separator for Hashed v1 permanent account identifiers.
pub const ACCOUNT_DOMAIN: &[u8] = b"bittensor/hashed/v1/account";

/// Domain separator for Hashed v1 public-key commitments.
pub const KEY_DOMAIN: &[u8] = b"bittensor/hashed/v1/key";

/// Domain separator for Hashed v1 transaction signing hashes.
pub const TRANSACTION_DOMAIN: &[u8] = b"bittensor/hashed/v1/transaction";

/// HKDF-SHA-256 salt for Hashed v1 per-generation seed derivation.
pub const DERIVATION_SALT: &[u8] = b"bittensor/hashed/v1/derive";

/// Bytes of the HKDF `info` tuple: `SCALE((1u8, scheme: u8, generation: u64))`.
const DERIVATION_INFO_BYTES: usize = 10;

/// Byte offset of `generation` inside a 106-byte `SignerAddress`.
const SIGNER_GENERATION_OFFSET: usize = 34;

/// Byte offset of `public_key` inside a 106-byte `SignerAddress`.
const SIGNER_PUBLIC_KEY_OFFSET: usize = 42;

/// Byte offset of `next_commitment` inside a 106-byte `SignerAddress`.
const SIGNER_NEXT_COMMITMENT_OFFSET: usize = 74;

const _: () = assert!(
    DESCRIPTOR_BYTES == 2 + COMMITMENT_BYTES
        && SIGNER_ADDRESS_BYTES
            == ss58::ACCOUNT_ID_BYTES + 2 + 8 + PUBLIC_KEY_BYTES + COMMITMENT_BYTES
        && PROOF_BYTES == 8 + PUBLIC_KEY_BYTES + COMMITMENT_BYTES + SIGNATURE_BYTES,
    "Hashed v1 wire lengths match subtensor-hashed"
);

/// Underlying classical signature scheme carried by Hashed v1 authorization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum HashedScheme {
    /// Schnorr signatures over ristretto255 (`sr25519`, wire tag `1`).
    Sr25519 = SR25519_SCHEME_TAG,
    /// Ed25519 signatures over Edwards25519 (wire tag `3`).
    Ed25519 = ED25519_SCHEME_TAG,
}

const _: () = assert!(size_of::<HashedScheme>() == 1, "HashedScheme has single-byte wire layout");

impl HashedScheme {
    /// Parses a Hashed v1 wire scheme tag.
    #[must_use]
    pub const fn parse(byte: u8) -> Option<Self> {
        match byte {
            SR25519_SCHEME_TAG => Some(Self::Sr25519),
            ED25519_SCHEME_TAG => Some(Self::Ed25519),
            _ => None,
        }
    }

    /// Returns the wire scheme tag.
    #[must_use]
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Sr25519 => SR25519_SCHEME_TAG,
            Self::Ed25519 => ED25519_SCHEME_TAG,
        }
    }
}

/// Reasons a Hashed v1 descriptor is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescriptorError {
    /// The encoded descriptor does not have length [`DESCRIPTOR_BYTES`] (`34`).
    InvalidLength,
    /// The scheme byte is neither `1` (`Sr25519`) nor `3` (`Ed25519`).
    UnsupportedScheme,
    /// The version byte is not [`VERSION`] (`1`).
    UnsupportedVersion,
    /// The initial commitment is all zero bytes.
    ZeroCommitment,
}

impl fmt::Display for DescriptorError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidLength => "Hashed v1 descriptor length is not 34 bytes",
            Self::UnsupportedScheme => "Hashed v1 descriptor scheme tag is unsupported",
            Self::UnsupportedVersion => "Hashed v1 descriptor version is not 1",
            Self::ZeroCommitment => "Hashed v1 descriptor initial commitment is all zeros",
        })
    }
}

impl Error for DescriptorError {}

/// A validated 34-byte Hashed v1 account descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Descriptor {
    /// Underlying classical signature scheme.
    scheme: HashedScheme,
    /// Initial 32-byte key commitment (always non-zero).
    initial_commitment: [u8; COMMITMENT_BYTES],
}

impl Descriptor {
    /// Validates `scheme` and `initial_commitment` and constructs a [`Descriptor`].
    pub fn try_new(
        scheme: HashedScheme,
        initial_commitment: &[u8; COMMITMENT_BYTES],
    ) -> Result<Self, DescriptorError> {
        if *initial_commitment == [0_u8; COMMITMENT_BYTES] {
            return Err(DescriptorError::ZeroCommitment);
        }
        Ok(Self { scheme, initial_commitment: *initial_commitment })
    }

    // laws: unverified -- splits fixed wire header and commitment via split_first_chunk
    /// Parses and validates a 34-byte encoded Hashed v1 descriptor.
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorError> {
        let Some((&[version, scheme_tag], rest)) = bytes.split_first_chunk::<2>() else {
            return Err(DescriptorError::InvalidLength);
        };
        let Some((commitment, trailing)) = rest.split_first_chunk::<COMMITMENT_BYTES>() else {
            return Err(DescriptorError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(DescriptorError::InvalidLength);
        }
        if version != VERSION {
            return Err(DescriptorError::UnsupportedVersion);
        }
        let Some(scheme) = HashedScheme::parse(scheme_tag) else {
            return Err(DescriptorError::UnsupportedScheme);
        };
        Self::try_new(scheme, commitment)
    }

    /// Returns whether transitioning from `current` to `next` obeys Hashed v1 rotation rules.
    #[must_use]
    pub fn accepts_next_commitment(
        current: &[u8; COMMITMENT_BYTES],
        next: &[u8; COMMITMENT_BYTES],
    ) -> bool {
        let zero = [0_u8; COMMITMENT_BYTES];
        *current != zero && *next != zero && next != current
    }

    /// Returns this descriptor's classical signature scheme.
    #[must_use]
    pub const fn scheme(&self) -> HashedScheme {
        self.scheme
    }

    /// Borrows this descriptor's 32-byte initial commitment.
    #[must_use]
    pub const fn initial_commitment(&self) -> &[u8; COMMITMENT_BYTES] {
        &self.initial_commitment
    }

    // laws: unverified -- writes fixed wire bytes via split_first_chunk_mut and loop copy
    /// Encodes this descriptor into its canonical 34-byte wire representation.
    #[must_use]
    pub fn encode(&self) -> [u8; DESCRIPTOR_BYTES] {
        let mut encoded = [0_u8; DESCRIPTOR_BYTES];
        if let Some((head, tail)) = encoded.split_first_chunk_mut::<2>() {
            *head = [VERSION, self.scheme.as_byte()];
            pq_descriptor::copy_bytes(tail, &self.initial_commitment);
        }
        encoded
    }

    // laws: unverified -- hashes encoded descriptor via foreign bittensor_crypto BLAKE2b
    /// Derives the permanent 32-byte account identifier bound to this descriptor.
    #[must_use]
    pub fn account_id(&self) -> [u8; ss58::ACCOUNT_ID_BYTES] {
        let encoded = self.encode();
        let mut account = [0_u8; ss58::ACCOUNT_ID_BYTES];
        Blake2b::<{ ss58::ACCOUNT_ID_BYTES }>::hash_parts_public(
            &[ACCOUNT_DOMAIN, &encoded],
            &mut account,
        );
        account
    }
}

/// Reasons a Hashed v1 `SignerAddress` or `Proof` fails parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The byte slice does not match the exact fixed wire length.
    InvalidLength,
    /// The scheme byte is neither `1` (`Sr25519`) nor `3` (`Ed25519`).
    UnsupportedScheme,
    /// The version byte is not [`VERSION`] (`1`).
    UnsupportedVersion,
}

impl fmt::Display for ParseError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidLength => "Hashed v1 signer address or proof length is invalid",
            Self::UnsupportedScheme => "Hashed v1 scheme tag is unsupported",
            Self::UnsupportedVersion => "Hashed v1 version byte is not 1",
        })
    }
}

impl Error for ParseError {}

/// Zero-copy borrowed view over an encoded 106-byte Hashed v1 `SignerAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignerAddressRef<'bytes> {
    /// Raw 106-byte wire encoding.
    bytes: &'bytes [u8; SIGNER_ADDRESS_BYTES],
    /// Parsed signature scheme at byte 33.
    scheme: HashedScheme,
}

impl<'bytes> SignerAddressRef<'bytes> {
    // laws: unverified -- splits fixed 106-byte wire array via split_first_chunk
    /// Parses a 106-byte `MultiAddress::Raw` payload as a Hashed v1 `SignerAddress`.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<SIGNER_ADDRESS_BYTES>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        let Some(&version) = array.get(ss58::ACCOUNT_ID_BYTES) else {
            return Err(ParseError::InvalidLength);
        };
        if version != VERSION {
            return Err(ParseError::UnsupportedVersion);
        }
        let Some(&scheme_byte) = array.get(ss58::ACCOUNT_ID_BYTES + 1) else {
            return Err(ParseError::InvalidLength);
        };
        let Some(scheme) = HashedScheme::parse(scheme_byte) else {
            return Err(ParseError::UnsupportedScheme);
        };
        Ok(Self { bytes: array, scheme })
    }

    /// Borrows the complete 106-byte wire encoding.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; SIGNER_ADDRESS_BYTES] {
        self.bytes
    }

    // laws: unverified -- borrows fixed leading account chunk via split_first_chunk
    /// Borrows the 32-byte permanent account identifier.
    #[must_use]
    pub fn account(self) -> &'bytes [u8; ss58::ACCOUNT_ID_BYTES] {
        let Some((account, _)) = self.bytes.split_first_chunk::<{ ss58::ACCOUNT_ID_BYTES }>()
        else {
            unreachable!("a 106-byte signer address begins with a 32-byte account id")
        };
        account
    }

    /// Returns the parsed classical signature scheme.
    #[must_use]
    pub const fn scheme(self) -> HashedScheme {
        self.scheme
    }

    // laws: unverified -- reads little-endian generation field via split_at_checked
    /// Returns the little-endian signing generation.
    #[must_use]
    pub fn generation(self) -> u64 {
        let Some((_, rest)) = self.bytes.split_at_checked(SIGNER_GENERATION_OFFSET) else {
            unreachable!("offset 34 lies within a 106-byte signer address")
        };
        let Some((raw, _)) = rest.split_first_chunk::<8>() else {
            unreachable!("generation is 8 bytes at offset 34")
        };
        u64::from_le_bytes(*raw)
    }

    // laws: unverified -- borrows fixed public-key chunk via split_at_checked
    /// Borrows the disclosed 32-byte public key for the active generation.
    #[must_use]
    pub fn public_key(self) -> &'bytes [u8; PUBLIC_KEY_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(SIGNER_PUBLIC_KEY_OFFSET) else {
            unreachable!("offset 42 lies within a 106-byte signer address")
        };
        let Some((public_key, _)) = rest.split_first_chunk::<PUBLIC_KEY_BYTES>() else {
            unreachable!("public key is 32 bytes at offset 42")
        };
        public_key
    }

    // laws: unverified -- borrows fixed next-commitment chunk via split_at_checked
    /// Borrows the 32-byte commitment for the successor generation.
    #[must_use]
    pub fn next_commitment(self) -> &'bytes [u8; COMMITMENT_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(SIGNER_NEXT_COMMITMENT_OFFSET) else {
            unreachable!("offset 74 lies within a 106-byte signer address")
        };
        let Some((next, _)) = rest.split_first_chunk::<COMMITMENT_BYTES>() else {
            unreachable!("next commitment is 32 bytes at offset 74")
        };
        next
    }
}

/// Owned fields of a Hashed v1 `SignerAddress` (`106` bytes on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignerAddress {
    /// Permanent 32-byte account identifier.
    pub account: [u8; ss58::ACCOUNT_ID_BYTES],
    /// Underlying classical signature scheme.
    pub scheme: HashedScheme,
    /// Signing generation.
    pub generation: u64,
    /// Disclosed public key for `generation`.
    pub public_key: [u8; PUBLIC_KEY_BYTES],
    /// Commitment for `generation + 1`.
    pub next_commitment: [u8; COMMITMENT_BYTES],
}

impl SignerAddress {
    // laws: unverified -- delegates parsing through SignerAddressRef slice chunk splits
    /// Parses a 106-byte wire `SignerAddress` into owned fields.
    pub fn decode(bytes: &[u8]) -> Result<Self, ParseError> {
        let view = SignerAddressRef::parse(bytes)?;
        Ok(Self {
            account: *view.account(),
            scheme: view.scheme(),
            generation: view.generation(),
            public_key: *view.public_key(),
            next_commitment: *view.next_commitment(),
        })
    }

    // laws: unverified -- encodes fixed wire fields via split_first_chunk_mut
    /// Encodes this `SignerAddress` into its canonical 106-byte wire representation.
    #[must_use]
    pub fn encode(&self) -> [u8; SIGNER_ADDRESS_BYTES] {
        let mut encoded = [0_u8; SIGNER_ADDRESS_BYTES];
        write_signer_address(
            &self.account,
            self.scheme,
            self.generation,
            &self.public_key,
            &self.next_commitment,
            &mut encoded,
        );
        encoded
    }
}

/// Zero-copy borrowed view over an encoded 136-byte Hashed v1 SDK `Proof`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProofRef<'bytes> {
    /// Raw 136-byte wire encoding.
    bytes: &'bytes [u8; PROOF_BYTES],
}

impl<'bytes> ProofRef<'bytes> {
    // laws: unverified -- splits fixed 136-byte wire array via split_first_chunk
    /// Parses a 136-byte encoded Hashed v1 SDK `Proof`.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<PROOF_BYTES>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        Ok(Self { bytes: array })
    }

    /// Borrows the complete 136-byte wire encoding.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; PROOF_BYTES] {
        self.bytes
    }

    // laws: unverified -- reads little-endian generation field via split_first_chunk
    /// Returns the little-endian signing generation.
    #[must_use]
    pub fn generation(self) -> u64 {
        let Some((raw, _)) = self.bytes.split_first_chunk::<8>() else {
            unreachable!("generation is 8 bytes at offset 0")
        };
        u64::from_le_bytes(*raw)
    }

    // laws: unverified -- borrows fixed public-key chunk via split_at_checked
    /// Borrows the 32-byte public key at `generation`.
    #[must_use]
    pub fn public_key(self) -> &'bytes [u8; PUBLIC_KEY_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(8) else {
            unreachable!("offset 8 lies within a 136-byte proof")
        };
        let Some((public_key, _)) = rest.split_first_chunk::<PUBLIC_KEY_BYTES>() else {
            unreachable!("public key is 32 bytes at offset 8")
        };
        public_key
    }

    // laws: unverified -- borrows fixed next-commitment chunk via split_at_checked
    /// Borrows the 32-byte commitment for `generation + 1`.
    #[must_use]
    pub fn next_commitment(self) -> &'bytes [u8; COMMITMENT_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(40) else {
            unreachable!("offset 40 lies within a 136-byte proof")
        };
        let Some((next, _)) = rest.split_first_chunk::<COMMITMENT_BYTES>() else {
            unreachable!("next commitment is 32 bytes at offset 40")
        };
        next
    }

    // laws: unverified -- borrows fixed signature chunk via split_at_checked
    /// Borrows the 64-byte classical signature.
    #[must_use]
    pub fn signature(self) -> &'bytes [u8; SIGNATURE_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(72) else {
            unreachable!("offset 72 lies within a 136-byte proof")
        };
        let Some((signature, _)) = rest.split_first_chunk::<SIGNATURE_BYTES>() else {
            unreachable!("signature is 64 bytes at offset 72")
        };
        signature
    }
}

/// Independently trusted Hashed v1 authority state used for authorization verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Authority {
    /// Permanent Hashed v1 descriptor.
    pub descriptor: Descriptor,
    /// Active signing generation.
    pub generation: u64,
    /// Expected 32-byte key commitment at `generation`.
    pub expected_commitment: [u8; COMMITMENT_BYTES],
}

/// Caller-supplied authority fields for signing with a pre-derived generation key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SigningAuthority<'bytes> {
    /// Permanent 32-byte account identifier.
    pub account: &'bytes [u8; ss58::ACCOUNT_ID_BYTES],
    /// Active signing generation (must be below `u64::MAX`).
    pub generation: u64,
    /// Commitment for `generation + 1` (must be non-zero and distinct from current commitment).
    pub next_commitment: &'bytes [u8; COMMITMENT_BYTES],
}

/// Reasons Hashed v1 authorization signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// Signing generation reached `u64::MAX` and cannot rotate further.
    GenerationExhausted,
    /// The supplied next commitment is zero or equals the current key commitment.
    InvalidNextCommitment,
    /// The underlying classical signing operation rejected the witness or transcript.
    InvalidSignature,
    /// The unshortened signing payload overflows or exceeds `16 MiB`.
    PayloadTooLarge,
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::GenerationExhausted => "Hashed v1 signing generation reached u64::MAX",
            Self::InvalidNextCommitment => "Hashed v1 next commitment is zero or unchanged",
            Self::InvalidSignature => "Hashed v1 classical signing operation failed",
            Self::PayloadTooLarge => "Hashed v1 signing payload exceeds 16 MiB",
        })
    }
}

impl Error for SignError {}

/// Reasons Hashed v1 authorization verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The signer address account does not match `authority.descriptor.account_id()`.
    AccountMismatch,
    /// The disclosed public key does not hash to `authority.expected_commitment`.
    CommitmentMismatch,
    /// The active generation is `u64::MAX` and cannot rotate.
    GenerationExhausted,
    /// The proof generation does not match `authority.generation`.
    GenerationMismatch,
    /// The next commitment is zero or equals the active commitment.
    InvalidNextCommitment,
    /// The classical signature is malformed or does not verify over the signing hash.
    InvalidSignature,
    /// The unshortened signing payload overflows or exceeds `16 MiB`.
    PayloadTooLarge,
    /// The signer address or authority scheme does not match the verifier's scheme.
    SchemeMismatch,
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::AccountMismatch => "Hashed v1 signer address account disagrees with authority",
            Self::CommitmentMismatch => "Hashed v1 public key commitment disagrees with authority",
            Self::GenerationExhausted => "Hashed v1 authority generation reached u64::MAX",
            Self::GenerationMismatch => "Hashed v1 proof generation disagrees with authority",
            Self::InvalidNextCommitment => "Hashed v1 next commitment violates rotation policy",
            Self::InvalidSignature => "Hashed v1 signature failed verification",
            Self::PayloadTooLarge => "Hashed v1 signing payload exceeds 16 MiB",
            Self::SchemeMismatch => "Hashed v1 signature scheme disagrees with verifier",
        })
    }
}

impl Error for VerifyError {}

// laws: unverified -- hashes key commitment through foreign bittensor_crypto BLAKE2b
/// Computes the 32-byte Hashed v1 key commitment:
/// `blake2_256(b"bittensor/hashed/v1/key" || [1, scheme] || public_key)`.
#[must_use]
pub fn key_commitment(
    scheme: HashedScheme,
    public_key: &[u8; PUBLIC_KEY_BYTES],
) -> [u8; COMMITMENT_BYTES] {
    let mut commitment = [0_u8; COMMITMENT_BYTES];
    Blake2b::<COMMITMENT_BYTES>::hash_parts_public(
        &[KEY_DOMAIN, &[VERSION, scheme.as_byte()], public_key],
        &mut commitment,
    );
    commitment
}

// laws: unverified -- hashes descriptor account id through foreign bittensor_crypto BLAKE2b
/// Computes the 32-byte permanent account identifier of `descriptor`:
/// `blake2_256(b"bittensor/hashed/v1/account" || descriptor_34)`.
#[must_use]
pub fn account_id(descriptor: &Descriptor) -> [u8; ss58::ACCOUNT_ID_BYTES] {
    descriptor.account_id()
}

// laws: unverified -- streams foreign bittensor_runtime Payload through foreign BLAKE2b
/// Computes the 32-byte Hashed v1 transaction signing hash over the complete unshortened
/// `payload` (at most `16 MiB`, never applying Substrate's 256-byte shortening rule).
pub fn signing_hash(
    signer_address: &[u8; SIGNER_ADDRESS_BYTES],
    payload: &Payload<'_>,
) -> Result<[u8; COMMITMENT_BYTES], FeedError> {
    if payload.unshortened_byte_len().is_none() {
        return Err(FeedError::TooLarge);
    }
    let mut hash = Blake2b::<COMMITMENT_BYTES>::EMPTY;
    hash.update_public(TRANSACTION_DOMAIN);
    hash.update_public(signer_address);
    payload.feed(&mut |chunk| hash.update_public(chunk))?;
    let mut digest = [0_u8; COMMITMENT_BYTES];
    hash.finalize_public(&mut digest);
    Ok(digest)
}

// laws: unverified -- hashes payload bytes via foreign bittensor_runtime and BLAKE2b
/// Computes the 32-byte Hashed v1 transaction signing hash for a contiguous encoded `payload`
/// slice (at most `16 MiB`).
pub fn signing_hash_bytes(
    signer_address: &[u8; SIGNER_ADDRESS_BYTES],
    payload: &[u8],
) -> Result<[u8; COMMITMENT_BYTES], FeedError> {
    let wrapped = Payload { call: payload, extension: &[], implicit: &[] };
    signing_hash(signer_address, &wrapped)
}

// laws: unverified -- derives per-generation seed via foreign bittensor_crypto HKDF-SHA-256
/// Derives the 32-byte Hashed v1 per-generation seed via RFC 5869 `HKDF-SHA-256` into `output`.
pub fn derive_seed(
    master: &MasterSeed,
    scheme: HashedScheme,
    generation: u64,
    output: &mut DerivedSeed,
) {
    let mut info = [0_u8; DERIVATION_INFO_BYTES];
    if let Some((head, tail)) = info.split_first_chunk_mut::<2>() {
        *head = [VERSION, scheme.as_byte()];
        pq_descriptor::copy_bytes(tail, &generation.to_le_bytes());
    }
    let Ok(()) = HkdfSha256::derive(
        DERIVATION_SALT,
        master.expose_secret(),
        &info,
        output.expose_secret_mut(),
    ) else {
        return;
    };
}

// laws: unverified -- expands foreign bittensor_crypto sr25519 Keypair from derived seed
/// Derives the Hashed v1 `sr25519` keypair for `generation` in place into `output`.
pub fn derive_sr25519_keypair(master: &MasterSeed, generation: u64, output: &mut sr25519::Keypair) {
    let mut seed = DerivedSeed::ZERO;
    derive_seed(master, HashedScheme::Sr25519, generation, &mut seed);
    output.expand(seed.expose_secret());
}

// laws: unverified -- derives sr25519 keypair and hashes commitment via foreign crypto
/// Computes the Hashed v1 `sr25519` key commitment for `generation`.
#[must_use]
pub fn derive_sr25519_commitment(master: &MasterSeed, generation: u64) -> [u8; COMMITMENT_BYTES] {
    let mut keypair = sr25519::Keypair::ZERO;
    derive_sr25519_keypair(master, generation, &mut keypair);
    key_commitment(HashedScheme::Sr25519, &keypair.public_key().bytes)
}

/// Builds a Hashed v1 descriptor from `scheme` and a generation-0 `public_key`.
pub(crate) fn descriptor_of(
    scheme: HashedScheme,
    public_key: &[u8; PUBLIC_KEY_BYTES],
) -> Descriptor {
    Descriptor { scheme, initial_commitment: key_commitment(scheme, public_key) }
}

// laws: unverified -- derives generation-zero sr25519 commitment via foreign bittensor_crypto
/// Derives the permanent Hashed v1 `sr25519` descriptor (generation 0 commitment).
#[must_use]
pub fn derive_sr25519_descriptor(master: &MasterSeed) -> Descriptor {
    let initial = derive_sr25519_commitment(master, 0);
    Descriptor { scheme: HashedScheme::Sr25519, initial_commitment: initial }
}

// laws: unverified -- writes foreign bittensor_crypto Ed25519 Seed from derived seed
/// Derives the Hashed v1 `Ed25519` seed for `generation` in place into `output`.
pub fn derive_ed25519_seed(master: &MasterSeed, generation: u64, output: &mut ed25519::Seed) {
    let mut seed = DerivedSeed::ZERO;
    derive_seed(master, HashedScheme::Ed25519, generation, &mut seed);
    output.fill(seed.expose_secret());
}

// laws: unverified -- derives Ed25519 seed and hashes commitment via foreign crypto
/// Computes the Hashed v1 `Ed25519` key commitment for `generation`.
#[must_use]
pub fn derive_ed25519_commitment(master: &MasterSeed, generation: u64) -> [u8; COMMITMENT_BYTES] {
    let mut seed = ed25519::Seed::ZERO;
    derive_ed25519_seed(master, generation, &mut seed);
    key_commitment(HashedScheme::Ed25519, &seed.public_key().bytes)
}

// laws: unverified -- derives generation-zero Ed25519 commitment via foreign bittensor_crypto
/// Derives the permanent Hashed v1 `Ed25519` descriptor (generation 0 commitment).
#[must_use]
pub fn derive_ed25519_descriptor(master: &MasterSeed) -> Descriptor {
    let initial = derive_ed25519_commitment(master, 0);
    Descriptor { scheme: HashedScheme::Ed25519, initial_commitment: initial }
}

// laws: unverified -- packs 136-byte proof array via split_first_chunk_mut
/// Encodes a 136-byte Hashed v1 SDK `Proof` from its fields.
#[must_use]
pub fn encode_proof(
    generation: u64,
    public_key: &[u8; PUBLIC_KEY_BYTES],
    next_commitment: &[u8; COMMITMENT_BYTES],
    signature: &[u8; SIGNATURE_BYTES],
) -> [u8; PROOF_BYTES] {
    let mut encoded = [0_u8; PROOF_BYTES];
    if let Some((gen_slot, rest)) = encoded.split_first_chunk_mut::<8>()
        && let Some((pk_slot, rest)) = rest.split_first_chunk_mut::<PUBLIC_KEY_BYTES>()
        && let Some((next_slot, sig_slot)) = rest.split_first_chunk_mut::<COMMITMENT_BYTES>()
    {
        *gen_slot = generation.to_le_bytes();
        *pk_slot = *public_key;
        *next_slot = *next_commitment;
        pq_descriptor::copy_bytes(sig_slot, signature);
    }
    encoded
}

// laws: unverified -- signs payload with foreign bittensor_crypto sr25519 Keypair
/// Signs `payload` with a pre-derived Hashed v1 `sr25519` `keypair`, writing the 106-byte
/// `SignerAddress` to `output_address` and the 64-byte signature to `output_signature`.
pub fn sign_sr25519_with_keypair(
    keypair: &sr25519::Keypair,
    authority: &SigningAuthority<'_>,
    payload: &Payload<'_>,
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    output_address: &mut [u8; SIGNER_ADDRESS_BYTES],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let public_key = keypair.public_key().bytes;
    let hash = prepare_signing_hash(
        HashedScheme::Sr25519,
        &public_key,
        authority,
        payload,
        output_address,
    )?;
    let input = sr25519::SignInput { context: extrinsic::SUBSTRATE, message: &hash };
    if keypair.sign(&input, entropy, output_signature).is_err() {
        wipe::bytes(output_address);
        wipe::bytes(output_signature);
        return Err(SignError::InvalidSignature);
    }
    Ok(())
}

// laws: unverified -- derives sr25519 keypair and signs foreign Payload via foreign crypto
/// Derives the `sr25519` keypair for `generation` and successor commitment from `master` and
/// signs `payload`, writing `output_address` and `output_signature`.
pub fn sign_sr25519_from_master(
    master: &MasterSeed,
    generation: u64,
    payload: &Payload<'_>,
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    output_address: &mut [u8; SIGNER_ADDRESS_BYTES],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let Some(next_generation) = generation.checked_add(1) else {
        return Err(SignError::GenerationExhausted);
    };
    if payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    let mut keypair = sr25519::Keypair::ZERO;
    derive_sr25519_keypair(master, 0, &mut keypair);
    let account = descriptor_of(HashedScheme::Sr25519, &keypair.public_key().bytes).account_id();
    if generation != 0 {
        derive_sr25519_keypair(master, generation, &mut keypair);
    }
    let next_commitment = derive_sr25519_commitment(master, next_generation);
    let authority =
        SigningAuthority { account: &account, generation, next_commitment: &next_commitment };
    sign_sr25519_with_keypair(
        &keypair,
        &authority,
        payload,
        entropy,
        output_address,
        output_signature,
    )
}

// laws: unverified -- signs payload with foreign bittensor_crypto Ed25519 Seed
/// Signs `payload` with a pre-derived Hashed v1 `Ed25519` `seed`, writing the 106-byte
/// `SignerAddress` to `output_address` and the 64-byte signature to `output_signature`.
pub fn sign_ed25519_with_seed(
    seed: &ed25519::Seed,
    authority: &SigningAuthority<'_>,
    payload: &Payload<'_>,
    output_address: &mut [u8; SIGNER_ADDRESS_BYTES],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let public_key = seed.public_key().bytes;
    sign_ed25519_with_public_key(
        seed,
        &public_key,
        authority,
        payload,
        output_address,
        output_signature,
    )
}

// laws: unverified -- derives Ed25519 seed and signs foreign Payload via foreign crypto
/// Derives the `Ed25519` seed for `generation` and successor commitment from `master` and signs
/// `payload`, writing `output_address` and `output_signature`.
pub fn sign_ed25519_from_master(
    master: &MasterSeed,
    generation: u64,
    payload: &Payload<'_>,
    output_address: &mut [u8; SIGNER_ADDRESS_BYTES],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let Some(next_generation) = generation.checked_add(1) else {
        return Err(SignError::GenerationExhausted);
    };
    if payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    let mut seed = ed25519::Seed::ZERO;
    derive_ed25519_seed(master, 0, &mut seed);
    let gen0_public_key = seed.public_key().bytes;
    let account = descriptor_of(HashedScheme::Ed25519, &gen0_public_key).account_id();
    let public_key = if generation == 0 {
        gen0_public_key
    } else {
        derive_ed25519_seed(master, generation, &mut seed);
        seed.public_key().bytes
    };
    let next_commitment = derive_ed25519_commitment(master, next_generation);
    let authority =
        SigningAuthority { account: &account, generation, next_commitment: &next_commitment };
    sign_ed25519_with_public_key(
        &seed,
        &public_key,
        &authority,
        payload,
        output_address,
        output_signature,
    )
}

// laws: unverified -- verifies sr25519 signature over foreign Payload via foreign crypto
/// Verifies a Hashed v1 `sr25519` `SignerAddressRef` and 64-byte `signature` over `payload`
/// against independently trusted `authority`, returning the verified successor commitment.
pub fn verify_sr25519_signer_address(
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; SIGNATURE_BYTES],
    payload: &Payload<'_>,
    authority: &Authority,
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    let account = authority.descriptor.account_id();
    verify_sr25519_for_account(signer_address, signature, payload, authority, &account)
}

// laws: unverified -- verifies Ed25519 signature over foreign Payload via foreign crypto
/// Verifies a Hashed v1 `Ed25519` `SignerAddressRef` and 64-byte `signature` over `payload`
/// against independently trusted `authority`, returning the verified successor commitment.
pub fn verify_ed25519_signer_address(
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; SIGNATURE_BYTES],
    payload: &Payload<'_>,
    authority: &Authority,
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    let account = authority.descriptor.account_id();
    verify_ed25519_for_account(signer_address, signature, payload, authority, &account)
}

// laws: unverified -- verifies sr25519 proof over foreign Payload via foreign crypto
/// Verifies a 136-byte Hashed v1 `sr25519` SDK [`ProofRef`] over `payload` against `authority`,
/// returning the verified successor commitment.
pub fn verify_sr25519_proof(
    proof: ProofRef<'_>,
    payload: &Payload<'_>,
    authority: &Authority,
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    let account = authority.descriptor.account_id();
    let mut address_bytes = [0_u8; SIGNER_ADDRESS_BYTES];
    write_signer_address(
        &account,
        authority.descriptor.scheme(),
        proof.generation(),
        proof.public_key(),
        proof.next_commitment(),
        &mut address_bytes,
    );
    let Ok(signer_address) = SignerAddressRef::parse(&address_bytes) else {
        return Err(VerifyError::SchemeMismatch);
    };
    verify_sr25519_for_account(signer_address, proof.signature(), payload, authority, &account)
}

// laws: unverified -- verifies Ed25519 proof over foreign Payload via foreign crypto
/// Verifies a 136-byte Hashed v1 `Ed25519` SDK [`ProofRef`] over `payload` against `authority`,
/// returning the verified successor commitment.
pub fn verify_ed25519_proof(
    proof: ProofRef<'_>,
    payload: &Payload<'_>,
    authority: &Authority,
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    let account = authority.descriptor.account_id();
    let mut address_bytes = [0_u8; SIGNER_ADDRESS_BYTES];
    write_signer_address(
        &account,
        authority.descriptor.scheme(),
        proof.generation(),
        proof.public_key(),
        proof.next_commitment(),
        &mut address_bytes,
    );
    let Ok(signer_address) = SignerAddressRef::parse(&address_bytes) else {
        return Err(VerifyError::SchemeMismatch);
    };
    verify_ed25519_for_account(signer_address, proof.signature(), payload, authority, &account)
}

/// Signs `payload` with an `Ed25519` `seed` and its precomputed `public_key`.
fn sign_ed25519_with_public_key(
    seed: &ed25519::Seed,
    public_key: &[u8; PUBLIC_KEY_BYTES],
    authority: &SigningAuthority<'_>,
    payload: &Payload<'_>,
    output_address: &mut [u8; SIGNER_ADDRESS_BYTES],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let hash = prepare_signing_hash(
        HashedScheme::Ed25519,
        public_key,
        authority,
        payload,
        output_address,
    )?;
    let Ok(signature) = seed.sign(&hash) else {
        wipe::bytes(output_address);
        wipe::bytes(output_signature);
        return Err(SignError::InvalidSignature);
    };
    *output_signature = signature.bytes;
    Ok(())
}

/// Verifies a Hashed v1 `sr25519` signer address and signature using a precomputed `account`.
fn verify_sr25519_for_account(
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; SIGNATURE_BYTES],
    payload: &Payload<'_>,
    authority: &Authority,
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    let hash = verify_authority_and_hash(
        HashedScheme::Sr25519,
        signer_address,
        payload,
        authority,
        account,
    )?;
    let input = sr25519::SignInput { context: extrinsic::SUBSTRATE, message: &hash };
    let verified = sr25519::verify(
        &sr25519::Signature { bytes: *signature },
        &sr25519::PublicKey { bytes: *signer_address.public_key() },
        &input,
    );
    if matches!(verified, Ok(true)) {
        Ok(*signer_address.next_commitment())
    } else {
        Err(VerifyError::InvalidSignature)
    }
}

/// Verifies a Hashed v1 `Ed25519` signer address and signature using a precomputed `account`.
fn verify_ed25519_for_account(
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; SIGNATURE_BYTES],
    payload: &Payload<'_>,
    authority: &Authority,
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    let hash = verify_authority_and_hash(
        HashedScheme::Ed25519,
        signer_address,
        payload,
        authority,
        account,
    )?;
    let verified = ed25519::verify(
        &ed25519::Signature { bytes: *signature },
        &ed25519::PublicKey { bytes: *signer_address.public_key() },
        &hash,
    );
    if matches!(verified, Ok(true)) {
        Ok(*signer_address.next_commitment())
    } else {
        Err(VerifyError::InvalidSignature)
    }
}

/// Validates signing authority, encodes the 106-byte `SignerAddress` into `output_address`, and
/// returns its 32-byte signing hash.
fn prepare_signing_hash(
    scheme: HashedScheme,
    public_key: &[u8; PUBLIC_KEY_BYTES],
    authority: &SigningAuthority<'_>,
    payload: &Payload<'_>,
    output_address: &mut [u8; SIGNER_ADDRESS_BYTES],
) -> Result<[u8; COMMITMENT_BYTES], SignError> {
    if authority.generation == u64::MAX {
        return Err(SignError::GenerationExhausted);
    }
    let current = key_commitment(scheme, public_key);
    let zero = [0_u8; COMMITMENT_BYTES];
    if *authority.next_commitment == zero || *authority.next_commitment == current {
        return Err(SignError::InvalidNextCommitment);
    }
    if payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    write_signer_address(
        authority.account,
        scheme,
        authority.generation,
        public_key,
        authority.next_commitment,
        output_address,
    );
    match signing_hash(output_address, payload) {
        Ok(hash) => Ok(hash),
        Err(FeedError::TooLarge) => {
            wipe::bytes(output_address);
            Err(SignError::PayloadTooLarge)
        }
    }
}

/// Checks every Hashed v1 authority invariant and returns the 32-byte transaction signing hash.
fn verify_authority_and_hash(
    expected_scheme: HashedScheme,
    signer_address: SignerAddressRef<'_>,
    payload: &Payload<'_>,
    authority: &Authority,
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    if authority.descriptor.scheme() != expected_scheme
        || signer_address.scheme() != expected_scheme
    {
        return Err(VerifyError::SchemeMismatch);
    }
    if authority.generation == u64::MAX {
        return Err(VerifyError::GenerationExhausted);
    }
    if *signer_address.account() != *account {
        return Err(VerifyError::AccountMismatch);
    }
    if signer_address.generation() != authority.generation {
        return Err(VerifyError::GenerationMismatch);
    }
    if authority.generation == 0
        && authority.expected_commitment != *authority.descriptor.initial_commitment()
    {
        return Err(VerifyError::CommitmentMismatch);
    }
    let current = key_commitment(expected_scheme, signer_address.public_key());
    if current != authority.expected_commitment {
        return Err(VerifyError::CommitmentMismatch);
    }
    if !Descriptor::accepts_next_commitment(
        &authority.expected_commitment,
        signer_address.next_commitment(),
    ) {
        return Err(VerifyError::InvalidNextCommitment);
    }
    signing_hash(signer_address.as_bytes(), payload)
        .map_err(|FeedError::TooLarge| VerifyError::PayloadTooLarge)
}

/// Writes the canonical 106-byte Hashed v1 `SignerAddress` fields into `output`.
fn write_signer_address(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    scheme: HashedScheme,
    generation: u64,
    public_key: &[u8; PUBLIC_KEY_BYTES],
    next_commitment: &[u8; COMMITMENT_BYTES],
    output: &mut [u8; SIGNER_ADDRESS_BYTES],
) {
    if let Some((account_slot, rest)) = output.split_first_chunk_mut::<{ ss58::ACCOUNT_ID_BYTES }>()
        && let Some((header_slot, rest)) = rest.split_first_chunk_mut::<2>()
        && let Some((gen_slot, rest)) = rest.split_first_chunk_mut::<8>()
        && let Some((pk_slot, next_slot)) = rest.split_first_chunk_mut::<PUBLIC_KEY_BYTES>()
    {
        *account_slot = *account;
        *header_slot = [VERSION, scheme.as_byte()];
        *gen_slot = generation.to_le_bytes();
        *pk_slot = *public_key;
        pq_descriptor::copy_bytes(next_slot, next_commitment);
    }
}
