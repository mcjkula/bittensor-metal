//! ML-DSA-65 authorization (`VERSION = 2`, profiles `4` and `5`), commitments, deterministic
//! derivation, bounded fixed-account off-curve search, and streaming proof construction and
//! verification.
//!
//! Spec: `subtensor-hashed::mldsa` (`Descriptor = 66 B`, `Header = 2,058 B`,
//! `SignerAddress = 5,367 B`, `CARRIER_SIGNATURE = [0x4D; 64]`, `HKDF-SHA512`).
//! Commitments always hash `[2, 4]` even for fixed profile `5`.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::hkdf::HkdfSha512;
use bittensor_crypto::hash::keccak::Shake256;
use bittensor_crypto::mldsa::{KeygenScratch, SignScratch, SigningKey, VerifyScratch};
use bittensor_crypto::{ss58, wipe};
use bittensor_runtime::message::{FeedError, Payload};

use crate::authorization::pq_descriptor::{
    self, FixedAccount, PqAuthority, PqDescriptor, PqDescriptorError, PqProfile,
};
use crate::authorization::{self, DerivedSeed, MasterSeed};

/// Wire version of ML-DSA-65 descriptors, headers, and signer addresses.
pub const VERSION: u8 = pq_descriptor::VERSION;

/// Wire algorithm tag for rotating ML-DSA-65.
pub const ROTATING_ALGORITHM: u8 = pq_descriptor::MLDSA_ROTATING_TAG;

/// Wire algorithm tag for fixed ML-DSA-65.
pub const FIXED_ALGORITHM: u8 = pq_descriptor::MLDSA_FIXED_TAG;

/// Bytes of an ML-DSA-65 public key.
pub const PUBLIC_KEY_BYTES: usize = bittensor_crypto::mldsa::PUBLIC_KEY_BYTES;

/// Bytes of an ML-DSA-65 signature.
pub const SIGNATURE_BYTES: usize = bittensor_crypto::mldsa::SIGNATURE_BYTES;

/// Bytes of an ML-DSA-65 key commitment (`SHAKE256` output width).
pub const COMMITMENT_BYTES: usize = pq_descriptor::COMMITMENT_BYTES;

/// Bytes of an encoded ML-DSA-65 descriptor (`66`).
pub const DESCRIPTOR_BYTES: usize = pq_descriptor::DESCRIPTOR_BYTES;

/// Bytes of an encoded ML-DSA-65 `Header`:
/// `account(32) || version(1) || algorithm(1) || generation(8) || public_key(1952) || next(64)`.
pub const HEADER_BYTES: usize = 2_058;

/// Bytes of an encoded ML-DSA-65 `SignerAddress` carried in `MultiAddress::Raw`:
/// `Header(2058) || signature(3309)`.
pub const SIGNER_ADDRESS_BYTES: usize = 5_367;

/// Account-identifier domain separator for ML-DSA-65 descriptors.
pub const ACCOUNT_DOMAIN: &[u8] = pq_descriptor::MLDSA_ACCOUNT_DOMAIN;

/// Public-key commitment domain separator for ML-DSA-65.
pub const KEY_DOMAIN: &[u8] = b"bittensor/ms/v2/key";

/// Transaction transcript domain separator for ML-DSA-65.
pub const TRANSACTION_DOMAIN: &[u8] = b"bittensor/ms/v2/transaction";

/// FIPS 204 pure-mode context string for ML-DSA-65 transaction signing (18 ASCII bytes).
pub const TRANSACTION_CONTEXT: &[u8] = b"bittensor/ms/v2/tx";

/// HKDF-SHA-512 salt for ML-DSA-65 deterministic seed derivation.
pub const DERIVATION_SALT: &[u8] = b"bittensor/ms/v2/derive";

/// FIPS 204 pure-mode domain prefix byte (`0x00`).
const PURE_MODE_PREFIX: u8 = 0;

/// Exact length byte of [`TRANSACTION_CONTEXT`].
const TRANSACTION_CONTEXT_LEN_BYTE: u8 = 18;

/// Bytes of the HKDF `info` tuple: `SCALE((2u8, profile: u8, role: u8, index: u64))`.
const DERIVATION_INFO_BYTES: usize = 11;

/// Byte offset of `generation` inside an ML-DSA-65 header.
const GENERATION_OFFSET: usize = 34;

/// Byte offset of `next_commitment` inside an ML-DSA-65 header.
const NEXT_COMMITMENT_OFFSET: usize = pq_descriptor::HEADER_PREFIX_BYTES + PUBLIC_KEY_BYTES;

const _: () = assert!(
    TRANSACTION_CONTEXT.len() == 18
        && HEADER_BYTES == pq_descriptor::HEADER_PREFIX_BYTES + PUBLIC_KEY_BYTES + COMMITMENT_BYTES
        && SIGNER_ADDRESS_BYTES == HEADER_BYTES + SIGNATURE_BYTES
        && NEXT_COMMITMENT_OFFSET == 1_994,
    "ML-DSA-65 wire offsets and lengths match subtensor-hashed"
);

/// ML-DSA-65 authorization profile (`4` rotating or `5` fixed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum MlDsaProfile {
    /// Registered rotating ML-DSA-65 profile (`4`).
    Rotating = ROTATING_ALGORITHM,
    /// Stateless off-curve fixed ML-DSA-65 profile (`5`).
    Fixed = FIXED_ALGORITHM,
}

const _: () = assert!(size_of::<MlDsaProfile>() == 1, "MlDsaProfile has single-byte wire layout");

impl MlDsaProfile {
    /// Parses an ML-DSA-65 wire algorithm byte.
    #[must_use]
    pub const fn parse(byte: u8) -> Option<Self> {
        match byte {
            ROTATING_ALGORITHM => Some(Self::Rotating),
            FIXED_ALGORITHM => Some(Self::Fixed),
            _ => None,
        }
    }

    /// Returns the wire algorithm byte (`4` or `5`).
    #[must_use]
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Rotating => ROTATING_ALGORITHM,
            Self::Fixed => FIXED_ALGORITHM,
        }
    }

    /// Returns whether this profile rotates after every transaction.
    #[must_use]
    pub const fn is_rotating(self) -> bool {
        matches!(self, Self::Rotating)
    }

    /// Returns whether this profile is fixed and stateless.
    #[must_use]
    pub const fn is_fixed(self) -> bool {
        matches!(self, Self::Fixed)
    }

    /// Converts this ML-DSA-65 profile to the shared [`PqProfile`].
    #[must_use]
    pub const fn to_pq_profile(self) -> PqProfile {
        match self {
            Self::Rotating => PqProfile::MlDsaRotating,
            Self::Fixed => PqProfile::MlDsaFixed,
        }
    }
}

/// Reasons an ML-DSA-65 header or `SignerAddress` fails parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The input slice does not match the exact fixed wire length (`2,058` or `5,367`).
    InvalidLength,
    /// The algorithm byte is neither `4` nor `5`.
    UnsupportedProfile,
    /// The version byte is not `2`.
    UnsupportedVersion,
}

impl fmt::Display for ParseError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidLength => "ML-DSA-65 header or signer address length is invalid",
            Self::UnsupportedProfile => "ML-DSA-65 algorithm tag is unsupported",
            Self::UnsupportedVersion => "ML-DSA-65 version byte is not 2",
        })
    }
}

impl Error for ParseError {}

/// Zero-copy borrowed view over an encoded 2,058-byte ML-DSA-65 `Header`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeaderRef<'bytes> {
    /// Raw 2,058-byte wire header.
    bytes: &'bytes [u8; HEADER_BYTES],
    /// Parsed ML-DSA-65 profile at byte 33.
    profile: MlDsaProfile,
}

impl<'bytes> HeaderRef<'bytes> {
    // laws: unverified -- splits fixed 2,058-byte wire header via split_first_chunk
    /// Parses a 2,058-byte ML-DSA-65 header without allocating.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<HEADER_BYTES>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        Self::parse_array(array)
    }

    /// Borrows the complete 2,058-byte wire header.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; HEADER_BYTES] {
        self.bytes
    }

    // laws: unverified -- borrows fixed leading account chunk via split_first_chunk
    /// Borrows the 32-byte permanent account identifier.
    #[must_use]
    pub fn account(self) -> &'bytes [u8; ss58::ACCOUNT_ID_BYTES] {
        let Some((account, _)) = self.bytes.split_first_chunk::<{ ss58::ACCOUNT_ID_BYTES }>()
        else {
            unreachable!("a 2,058-byte ML-DSA header begins with a 32-byte account id")
        };
        account
    }

    /// Returns the parsed ML-DSA-65 profile (`Rotating` or `Fixed`).
    #[must_use]
    pub const fn profile(self) -> MlDsaProfile {
        self.profile
    }

    // laws: unverified -- reads little-endian generation field via split_at_checked
    /// Returns the little-endian signing generation.
    #[must_use]
    pub fn generation(self) -> u64 {
        let Some((_, rest)) = self.bytes.split_at_checked(GENERATION_OFFSET) else {
            unreachable!("offset 34 lies within a 2,058-byte ML-DSA header")
        };
        let Some((raw, _)) = rest.split_first_chunk::<8>() else {
            unreachable!("generation is 8 bytes at offset 34")
        };
        u64::from_le_bytes(*raw)
    }

    // laws: unverified -- borrows fixed public-key chunk via split_at_checked
    /// Borrows the 1,952-byte FIPS 204 ML-DSA-65 public key.
    #[must_use]
    pub fn public_key(self) -> &'bytes [u8; PUBLIC_KEY_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(pq_descriptor::HEADER_PREFIX_BYTES)
        else {
            unreachable!("offset 42 lies within a 2,058-byte ML-DSA header")
        };
        let Some((public_key, _)) = rest.split_first_chunk::<PUBLIC_KEY_BYTES>() else {
            unreachable!("ML-DSA public key is 1,952 bytes at offset 42")
        };
        public_key
    }

    // laws: unverified -- borrows fixed next-commitment chunk via split_at_checked
    /// Borrows the 64-byte next commitment.
    #[must_use]
    pub fn next_commitment(self) -> &'bytes [u8; COMMITMENT_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(NEXT_COMMITMENT_OFFSET) else {
            unreachable!("offset 1,994 lies within a 2,058-byte ML-DSA header")
        };
        let Some((next, _)) = rest.split_first_chunk::<COMMITMENT_BYTES>() else {
            unreachable!("next commitment is 64 bytes at offset 1,994")
        };
        next
    }

    // laws: unverified -- checks stateless off-curve invariants via foreign SHAKE256 and curve25519
    /// Returns whether this header satisfies all stateless fixed-profile (`5`) authority
    /// invariants, including `rejects_legacy_public_keys`.
    #[must_use]
    pub fn is_valid_stateless(self) -> bool {
        if self.profile != MlDsaProfile::Fixed || self.generation() != 0 {
            return false;
        }
        let current = commitment_bytes(self.public_key());
        if *self.next_commitment() != current {
            return false;
        }
        let Ok(descriptor) = PqDescriptor::try_new(PqProfile::MlDsaFixed, &current) else {
            return false;
        };
        *self.account() == descriptor.account_id()
    }

    /// Parses a fixed-width 2,058-byte array as an ML-DSA-65 header.
    fn parse_array(array: &'bytes [u8; HEADER_BYTES]) -> Result<Self, ParseError> {
        let Some(&version) = array.get(ss58::ACCOUNT_ID_BYTES) else {
            return Err(ParseError::InvalidLength);
        };
        if version != VERSION {
            return Err(ParseError::UnsupportedVersion);
        }
        let Some(&algorithm) = array.get(ss58::ACCOUNT_ID_BYTES + 1) else {
            return Err(ParseError::InvalidLength);
        };
        let Some(profile) = MlDsaProfile::parse(algorithm) else {
            return Err(ParseError::UnsupportedProfile);
        };
        Ok(Self { bytes: array, profile })
    }
}

/// Zero-copy borrowed view over an encoded 5,367-byte ML-DSA-65 `SignerAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignerAddressRef<'bytes> {
    /// Raw 5,367-byte wire `MultiAddress::Raw` payload.
    bytes: &'bytes [u8; SIGNER_ADDRESS_BYTES],
    /// Parsed ML-DSA-65 profile at byte 33.
    profile: MlDsaProfile,
}

impl<'bytes> SignerAddressRef<'bytes> {
    // laws: unverified -- splits fixed 5,367-byte wire payload via split_first_chunk
    /// Parses a 5,367-byte `MultiAddress::Raw` payload as an ML-DSA-65 `SignerAddress`.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<SIGNER_ADDRESS_BYTES>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        let Some((header_bytes, _)) = array.split_first_chunk::<HEADER_BYTES>() else {
            return Err(ParseError::InvalidLength);
        };
        let header = HeaderRef::parse_array(header_bytes)?;
        Ok(Self { bytes: array, profile: header.profile })
    }

    /// Borrows the complete 5,367-byte wire `SignerAddress`.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; SIGNER_ADDRESS_BYTES] {
        self.bytes
    }

    // laws: unverified -- borrows fixed leading header chunk via split_first_chunk
    /// Borrows the leading 2,058-byte [`HeaderRef`].
    #[must_use]
    pub fn header(self) -> HeaderRef<'bytes> {
        let Some((header_bytes, _)) = self.bytes.split_first_chunk::<HEADER_BYTES>() else {
            unreachable!("a 5,367-byte ML-DSA signer address begins with a 2,058-byte header")
        };
        HeaderRef { bytes: header_bytes, profile: self.profile }
    }

    // laws: unverified -- borrows fixed trailing signature chunk via split_at_checked
    /// Borrows the trailing 3,309-byte ML-DSA-65 signature.
    #[must_use]
    pub fn signature(self) -> &'bytes [u8; SIGNATURE_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(HEADER_BYTES) else {
            unreachable!("offset 2,058 lies within a 5,367-byte ML-DSA signer address")
        };
        let Some((signature, _)) = rest.split_first_chunk::<SIGNATURE_BYTES>() else {
            unreachable!("ML-DSA signature is 3,309 bytes at offset 2,058")
        };
        signature
    }
}

/// Inputs for signing an ML-DSA-65 transaction proof.
#[derive(Debug, Clone, Copy)]
pub struct SignRequest<'call> {
    /// Permanent 32-byte account identifier.
    pub account: &'call [u8; ss58::ACCOUNT_ID_BYTES],
    /// Selected ML-DSA-65 profile (`Rotating` or `Fixed`).
    pub profile: MlDsaProfile,
    /// Signing generation (`0` for `Fixed`, `< u64::MAX` for `Rotating`).
    pub generation: u64,
    /// Next 64-byte commitment (`== current` for `Fixed`, distinct non-zero for `Rotating`).
    pub next_commitment: &'call [u8; COMMITMENT_BYTES],
    /// Complete unshortened signing payload (`<= 16 MiB`).
    pub payload: &'call Payload<'call>,
    /// Hedging randomness (`[0; 32]` for deterministic signing).
    pub randomness: &'call [u8; bittensor_crypto::mldsa::RND_BYTES],
}

/// Reasons ML-DSA-65 key or account derivation fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeriveError {
    /// Derived commitment produced an invalid descriptor.
    InvalidDescriptor(PqDescriptorError),
    /// Bounded fixed-account search found no off-curve account within the search limit.
    SearchExhausted,
    /// The requested HKDF role byte is not [`authorization::ROLE_TRANSACTION`] (`0`).
    UnsupportedRole,
}

impl From<PqDescriptorError> for DeriveError {
    fn from(source: PqDescriptorError) -> Self {
        Self::InvalidDescriptor(source)
    }
}

impl fmt::Display for DeriveError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidDescriptor(_) => {
                "derived ML-DSA-65 commitment produced an invalid descriptor"
            }
            Self::SearchExhausted => "fixed ML-DSA-65 off-curve account search was exhausted",
            Self::UnsupportedRole => "ML-DSA-65 HKDF role byte is not supported",
        })
    }
}

impl Error for DeriveError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidDescriptor(source) => Some(source),
            Self::SearchExhausted | Self::UnsupportedRole => None,
        }
    }
}

/// Reasons ML-DSA-65 signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// The signing generation reached `u64::MAX` and cannot rotate further.
    GenerationExhausted,
    /// The supplied next commitment violates rotating policy (zero or unchanged).
    InvalidNextCommitment,
    /// Fixed-profile authority invariants (account, generation, off-curve, commitment) failed.
    InvalidStatelessAuthority,
    /// The unshortened signing payload or detached message exceeds `16 MiB`.
    PayloadTooLarge,
    /// The supplied signing key does not match the supplied public key.
    PublicKeyMismatch,
    /// The underlying FIPS 204 signing primitive failed.
    Sign(bittensor_crypto::mldsa::SignError),
}

impl From<bittensor_crypto::mldsa::SignError> for SignError {
    // laws: unverified -- wraps foreign bittensor_crypto ML-DSA signing error type
    fn from(source: bittensor_crypto::mldsa::SignError) -> Self {
        Self::Sign(source)
    }
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::GenerationExhausted => "ML-DSA-65 signing generation reached u64::MAX",
            Self::InvalidNextCommitment => "ML-DSA-65 next commitment violates rotating policy",
            Self::InvalidStatelessAuthority => {
                "ML-DSA-65 fixed-profile authority invariants failed"
            }
            Self::PayloadTooLarge => "ML-DSA-65 signing payload or message exceeds 16 MiB",
            Self::PublicKeyMismatch => "ML-DSA-65 signing key does not match public key",
            Self::Sign(_) => "ML-DSA-65 signing primitive failed",
        })
    }
}

impl Error for SignError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Sign(source) => Some(source),
            Self::GenerationExhausted
            | Self::InvalidNextCommitment
            | Self::InvalidStatelessAuthority
            | Self::PayloadTooLarge
            | Self::PublicKeyMismatch => None,
        }
    }
}

/// Reasons ML-DSA-65 authorization verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The proof account does not match `authority.descriptor.account_id()`.
    AccountMismatch,
    /// The proof public key does not hash to `authority.expected_commitment`.
    CommitmentMismatch,
    /// The active generation is `u64::MAX`.
    GenerationExhausted,
    /// The proof generation does not match `authority.generation`.
    GenerationMismatch,
    /// The proof next commitment violates the descriptor's rotation policy.
    InvalidNextCommitment,
    /// The ML-DSA-65 signature fails FIPS 204 bounded verification.
    InvalidSignature,
    /// Fixed-profile stateless authority invariants (including off-curve check) failed.
    InvalidStatelessAuthority,
    /// The unshortened signing payload overflows or exceeds `16 MiB`.
    PayloadTooLarge,
    /// The proof profile does not match `authority.descriptor.profile()`.
    ProfileMismatch,
    /// The supplied `PqAuthority` descriptor is not an ML-DSA-65 profile.
    UnsupportedDescriptorProfile,
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::AccountMismatch => "ML-DSA-65 proof account disagrees with authority",
            Self::CommitmentMismatch => "ML-DSA-65 public key commitment disagrees with authority",
            Self::GenerationExhausted => "ML-DSA-65 authority generation reached u64::MAX",
            Self::GenerationMismatch => "ML-DSA-65 proof generation disagrees with authority",
            Self::InvalidNextCommitment => "ML-DSA-65 next commitment violates rotation policy",
            Self::InvalidSignature => "ML-DSA-65 signature failed FIPS 204 verification",
            Self::InvalidStatelessAuthority => {
                "ML-DSA-65 fixed-profile authority invariants failed"
            }
            Self::PayloadTooLarge => "ML-DSA-65 signing payload exceeds 16 MiB",
            Self::ProfileMismatch => "ML-DSA-65 proof profile disagrees with authority",
            Self::UnsupportedDescriptorProfile => {
                "authority descriptor is not an ML-DSA-65 profile"
            }
        })
    }
}

impl Error for VerifyError {}

// laws: unverified -- hashes ML-DSA public key via foreign bittensor_crypto SHAKE256
/// Writes the 64-byte ML-DSA-65 key commitment of `public_key` into `output`:
/// `SHAKE256(b"bittensor/ms/v2/key" || [2, 4] || public_key, 64)`.
///
/// The domain tag is always `[2, 4]` even for fixed profile `5`.
pub fn commitment(public_key: &[u8; PUBLIC_KEY_BYTES], output: &mut [u8; COMMITMENT_BYTES]) {
    let mut xof = Shake256::EMPTY;
    xof.update(KEY_DOMAIN);
    xof.update(&[VERSION, ROTATING_ALGORITHM]);
    xof.update(public_key);
    let mut reader = xof.reader();
    reader.squeeze(output);
}

// laws: unverified -- hashes ML-DSA public key via foreign bittensor_crypto SHAKE256
/// Computes and returns the 64-byte ML-DSA-65 key commitment of `public_key`.
#[must_use]
pub fn commitment_bytes(public_key: &[u8; PUBLIC_KEY_BYTES]) -> [u8; COMMITMENT_BYTES] {
    let mut digest = [0_u8; COMMITMENT_BYTES];
    commitment(public_key, &mut digest);
    digest
}

// laws: unverified -- streams foreign bittensor_runtime Payload through foreign SHAKE256
/// Streams `header` and the unshortened `payload` (`<= 16 MiB`) into the FIPS 204 pure-mode
/// message representative `mu` (`64` bytes).
pub fn compute_mu(
    header: HeaderRef<'_>,
    payload: &Payload<'_>,
    output: &mut [u8; bittensor_crypto::mldsa::MU_BYTES],
) -> Result<(), FeedError> {
    if payload.unshortened_byte_len().is_none() {
        return Err(FeedError::TooLarge);
    }
    let mut tr = [0_u8; bittensor_crypto::mldsa::TR_BYTES];
    bittensor_crypto::mldsa::compute_tr(header.public_key(), &mut tr);
    compute_mu_with_tr(header, &tr, payload, output)
}

/// Streams `header` and the unshortened `payload` (`<= 16 MiB`) with a precomputed `tr` into the
/// FIPS 204 pure-mode message representative `mu` (`64` bytes).
fn compute_mu_with_tr(
    header: HeaderRef<'_>,
    tr: &[u8; bittensor_crypto::mldsa::TR_BYTES],
    payload: &Payload<'_>,
    output: &mut [u8; bittensor_crypto::mldsa::MU_BYTES],
) -> Result<(), FeedError> {
    if payload.unshortened_byte_len().is_none() {
        return Err(FeedError::TooLarge);
    }
    let mut xof = Shake256::EMPTY;
    xof.update(tr);
    xof.update(&[PURE_MODE_PREFIX, TRANSACTION_CONTEXT_LEN_BYTE]);
    xof.update(TRANSACTION_CONTEXT);
    xof.update(TRANSACTION_DOMAIN);
    xof.update(header.as_bytes());
    payload.feed(&mut |chunk| xof.update(chunk))?;
    let mut reader = xof.reader();
    reader.squeeze(output);
    Ok(())
}

// laws: unverified -- derives ML-DSA seed via foreign bittensor_crypto HKDF-SHA-512
/// Derives the 32-byte ML-DSA-65 seed for `(profile, role, index)` via RFC 5869 `HKDF-SHA-512`
/// into `output`.
pub fn derive_seed(
    master: &MasterSeed,
    profile: MlDsaProfile,
    role: u8,
    index: u64,
    output: &mut DerivedSeed,
) -> Result<(), DeriveError> {
    if role != authorization::ROLE_TRANSACTION {
        return Err(DeriveError::UnsupportedRole);
    }
    derive_transaction_seed(master, profile, index, output);
    Ok(())
}

// laws: unverified -- generates foreign bittensor_crypto ML-DSA keypair from derived seed
/// Derives the ML-DSA-65 public/secret keypair for `(profile, index)` directly into caller
/// buffers.
pub fn derive_keypair(
    master: &MasterSeed,
    profile: MlDsaProfile,
    index: u64,
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut SigningKey,
) {
    let mut seed = DerivedSeed::ZERO;
    derive_transaction_seed(master, profile, index, &mut seed);
    SigningKey::generate_into_bytes(seed.expose_secret(), scratch, output_public, output_secret);
}

// laws: unverified -- derives foreign ML-DSA keypair and SHAKE256 descriptor commitment
/// Derives the rotating ML-DSA-65 (`profile = 4`) generation-0 keypair and permanent descriptor.
pub fn derive_rotating_descriptor(
    master: &MasterSeed,
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut SigningKey,
) -> Result<PqDescriptor, DeriveError> {
    derive_keypair(master, MlDsaProfile::Rotating, 0, scratch, output_public, output_secret);
    let initial = commitment_bytes(output_public);
    PqDescriptor::try_new(PqProfile::MlDsaRotating, &initial)
        .map_err(DeriveError::InvalidDescriptor)
}

// laws: unverified -- scans foreign ML-DSA keypairs for an off-curve fixed account
/// Derives the fixed ML-DSA-65 (`profile = 5`) account by scanning indices
/// `0..authorization::MAX_STATELESS_KEY_ATTEMPTS` (`256`) for the first off-curve account.
pub fn derive_fixed_account(
    master: &MasterSeed,
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut SigningKey,
) -> Result<FixedAccount, DeriveError> {
    derive_fixed_account_within(
        master,
        authorization::MAX_STATELESS_KEY_ATTEMPTS,
        scratch,
        output_public,
        output_secret,
    )
}

// laws: unverified -- scans foreign ML-DSA keypairs in bounded loop for off-curve account
/// Derives the fixed ML-DSA-65 (`profile = 5`) account within `0..limit.min(256)` indices,
/// writing the winning keypair into caller buffers and failing closed on exhaustion.
pub fn derive_fixed_account_within(
    master: &MasterSeed,
    limit: u64,
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut SigningKey,
) -> Result<FixedAccount, DeriveError> {
    let bounded = limit.min(authorization::MAX_STATELESS_KEY_ATTEMPTS);
    for index in 0..bounded {
        derive_keypair(master, MlDsaProfile::Fixed, index, scratch, output_public, output_secret);
        let initial = commitment_bytes(output_public);
        if let Ok(descriptor) = PqDescriptor::try_new(PqProfile::MlDsaFixed, &initial) {
            return Ok(FixedAccount { descriptor, transaction_index: index });
        }
    }
    wipe::bytes(output_public);
    *output_secret = SigningKey::ZERO;
    Err(DeriveError::SearchExhausted)
}

// laws: unverified -- signs transaction proof with foreign bittensor_crypto ML-DSA SigningKey
/// Signs an ML-DSA-65 transaction proof using a pre-derived `signing_key` and `public_key`,
/// writing the 5,367-byte `SignerAddress` into `output`.
pub fn sign_with_key(
    signing_key: &SigningKey,
    public_key: &[u8; PUBLIC_KEY_BYTES],
    request: &SignRequest<'_>,
    scratch: &mut SignScratch,
    output: &mut [u8; SIGNER_ADDRESS_BYTES],
) -> Result<(), SignError> {
    let tr = validate_signing_key_match(signing_key, public_key)?;
    let _: [u8; COMMITMENT_BYTES] = validate_sign_policy(public_key, request)?;
    if request.payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    write_header(public_key, request, output);
    let mut mu = [0_u8; bittensor_crypto::mldsa::MU_BYTES];
    let header_ok = {
        let Some((header_bytes, _)) = output.split_first_chunk::<HEADER_BYTES>() else {
            wipe::bytes(output);
            return Err(SignError::PayloadTooLarge);
        };
        let header = HeaderRef { bytes: header_bytes, profile: request.profile };
        compute_mu_with_tr(header, &tr, request.payload, &mut mu)
    };
    if header_ok.is_err() {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    }
    let Some((_, sig_tail)) = output.split_at_mut_checked(HEADER_BYTES) else {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    };
    let Some((sig_slot, _)) = sig_tail.split_first_chunk_mut::<SIGNATURE_BYTES>() else {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    };
    if let Err(failure) = signing_key.sign_mu(&mu, request.randomness, scratch, sig_slot) {
        wipe::bytes(output);
        return Err(SignError::Sign(failure));
    }
    Ok(())
}

// laws: unverified -- derives foreign ML-DSA keypair and signs foreign Payload
/// Derives an ML-DSA-65 keypair from `seed` and signs the 5,367-byte `SignerAddress` into
/// `output`.
pub fn sign_from_seed(
    seed: &DerivedSeed,
    request: &SignRequest<'_>,
    keygen_scratch: &mut KeygenScratch,
    sign_scratch: &mut SignScratch,
    output: &mut [u8; SIGNER_ADDRESS_BYTES],
) -> Result<(), SignError> {
    if request.generation == u64::MAX {
        return Err(SignError::GenerationExhausted);
    }
    if request.payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    let mut public_key = [0_u8; PUBLIC_KEY_BYTES];
    let mut secret_key = SigningKey::ZERO;
    SigningKey::generate_into_bytes(
        seed.expose_secret(),
        keygen_scratch,
        &mut public_key,
        &mut secret_key,
    );
    sign_with_key(&secret_key, &public_key, request, sign_scratch, output)
}

// laws: unverified -- verifies ML-DSA signature over foreign Payload via foreign crypto
/// Verifies an ML-DSA-65 `SignerAddressRef` over the complete unshortened `payload`.
///
/// For `MlDsaProfile::Fixed`, validates all stateless off-curve authority invariants before
/// verifying the signature.
pub fn verify_proof(
    proof: SignerAddressRef<'_>,
    payload: &Payload<'_>,
    scratch: &mut VerifyScratch,
) -> Result<(), VerifyError> {
    let header = proof.header();
    if header.profile() == MlDsaProfile::Fixed && !header.is_valid_stateless() {
        return Err(VerifyError::InvalidStatelessAuthority);
    }
    verify_signature_with_header(header, proof.signature(), payload, scratch)
}

// laws: unverified -- verifies ML-DSA proof against authority and foreign Payload
/// Verifies an ML-DSA-65 `SignerAddressRef` against independently trusted `authority` and
/// `payload`.
pub fn verify_authorization(
    proof: SignerAddressRef<'_>,
    payload: &Payload<'_>,
    authority: &PqAuthority,
    scratch: &mut VerifyScratch,
) -> Result<(), VerifyError> {
    let descriptor = &authority.descriptor;
    if !descriptor.profile().is_mldsa() {
        return Err(VerifyError::UnsupportedDescriptorProfile);
    }
    if authority.generation == u64::MAX {
        return Err(VerifyError::GenerationExhausted);
    }
    if descriptor.profile().is_fixed() && authority.generation != 0 {
        return Err(VerifyError::InvalidStatelessAuthority);
    }
    let header = proof.header();
    if *header.account() != descriptor.account_id() {
        return Err(VerifyError::AccountMismatch);
    }
    if header.profile().as_byte() != descriptor.profile().as_byte() {
        return Err(VerifyError::ProfileMismatch);
    }
    if header.generation() != authority.generation {
        return Err(VerifyError::GenerationMismatch);
    }
    if authority.generation == 0
        && authority.expected_commitment != *descriptor.initial_commitment()
    {
        return Err(VerifyError::CommitmentMismatch);
    }
    let current = commitment_bytes(header.public_key());
    if current != authority.expected_commitment {
        return Err(VerifyError::CommitmentMismatch);
    }
    if !descriptor.accepts_next_commitment(&authority.expected_commitment, header.next_commitment())
    {
        return Err(VerifyError::InvalidNextCommitment);
    }
    verify_signature_with_header(header, proof.signature(), payload, scratch)
}

// laws: unverified -- verifies detached message via foreign bittensor_crypto ML-DSA verifier
/// Verifies a detached FIPS 204 pure-mode ML-DSA-65 signature enforcing Subtensor's 16 MiB
/// message limit and 255-byte context limit.
#[must_use]
pub fn verify_message(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    message: &[u8],
    context: &[u8],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    if message.len() > authorization::MAX_PAYLOAD_BYTES
        || context.len() > bittensor_crypto::mldsa::MAX_CONTEXT_BYTES
    {
        return false;
    }
    bittensor_crypto::mldsa::verify(public_key, context, message, signature, scratch)
}

// laws: unverified -- signs detached message via foreign bittensor_crypto ML-DSA SigningKey
/// Signs a detached FIPS 204 pure-mode ML-DSA-65 message enforcing Subtensor's 16 MiB message
/// limit.
pub fn sign_message(
    signing_key: &SigningKey,
    message: &[u8],
    context: &[u8],
    randomness: &[u8; bittensor_crypto::mldsa::RND_BYTES],
    scratch: &mut SignScratch,
    output: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    if message.len() > authorization::MAX_PAYLOAD_BYTES {
        return Err(SignError::PayloadTooLarge);
    }
    signing_key
        .sign_with_context(context, message, randomness, scratch, output)
        .map_err(SignError::Sign)
}

// laws: unverified -- hashes descriptor account id via foreign bittensor_crypto BLAKE2b
/// Returns the permanent 32-byte account identifier for an ML-DSA-65 descriptor.
#[must_use]
pub fn account_id(descriptor: &PqDescriptor) -> [u8; ss58::ACCOUNT_ID_BYTES] {
    descriptor.account_id()
}

/// Derives the 32-byte ML-DSA-65 transaction seed (`role = 0`) without a panic path.
fn derive_transaction_seed(
    master: &MasterSeed,
    profile: MlDsaProfile,
    index: u64,
    output: &mut DerivedSeed,
) {
    let mut info = [0_u8; DERIVATION_INFO_BYTES];
    if let Some((head, tail)) = info.split_first_chunk_mut::<3>() {
        *head = [VERSION, profile.as_byte(), authorization::ROLE_TRANSACTION];
        pq_descriptor::copy_bytes(tail, &index.to_le_bytes());
    }
    let Ok(()) = HkdfSha512::derive(
        DERIVATION_SALT,
        master.expose_secret(),
        &info,
        output.expose_secret_mut(),
    ) else {
        return;
    };
}

/// Checks that `signing_key`'s embedded `tr` matches `SHAKE256(public_key, 64)` and returns it.
fn validate_signing_key_match(
    signing_key: &SigningKey,
    public_key: &[u8; PUBLIC_KEY_BYTES],
) -> Result<[u8; bittensor_crypto::mldsa::TR_BYTES], SignError> {
    let mut secret_tr = [0_u8; bittensor_crypto::mldsa::TR_BYTES];
    signing_key.tr(&mut secret_tr);
    let mut public_tr = [0_u8; bittensor_crypto::mldsa::TR_BYTES];
    bittensor_crypto::mldsa::compute_tr(public_key, &mut public_tr);
    if secret_tr != public_tr {
        return Err(SignError::PublicKeyMismatch);
    }
    Ok(public_tr)
}

/// Enforces rotating or stateless fixed-profile authority invariants before signing, returning
/// the validated active commitment.
fn validate_sign_policy(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    request: &SignRequest<'_>,
) -> Result<[u8; COMMITMENT_BYTES], SignError> {
    if request.generation == u64::MAX {
        return Err(SignError::GenerationExhausted);
    }
    let current = commitment_bytes(public_key);
    let zero = [0_u8; COMMITMENT_BYTES];
    match request.profile {
        MlDsaProfile::Rotating => {
            if current == zero
                || *request.next_commitment == zero
                || *request.next_commitment == current
            {
                return Err(SignError::InvalidNextCommitment);
            }
        }
        MlDsaProfile::Fixed => {
            if request.generation != 0 || *request.next_commitment != current {
                return Err(SignError::InvalidStatelessAuthority);
            }
            let Ok(descriptor) = PqDescriptor::try_new(PqProfile::MlDsaFixed, &current) else {
                return Err(SignError::InvalidStatelessAuthority);
            };
            if *request.account != descriptor.account_id() {
                return Err(SignError::InvalidStatelessAuthority);
            }
        }
    }
    Ok(current)
}

/// Writes the 2,058-byte ML-DSA-65 header fields at the front of `output`.
fn write_header(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    request: &SignRequest<'_>,
    output: &mut [u8; SIGNER_ADDRESS_BYTES],
) {
    if let Some((account_slot, rest)) = output.split_first_chunk_mut::<{ ss58::ACCOUNT_ID_BYTES }>()
        && let Some((tag_slot, rest)) = rest.split_first_chunk_mut::<2>()
        && let Some((gen_slot, rest)) = rest.split_first_chunk_mut::<8>()
        && let Some((pk_slot, rest)) = rest.split_first_chunk_mut::<PUBLIC_KEY_BYTES>()
        && let Some((next_slot, _)) = rest.split_first_chunk_mut::<COMMITMENT_BYTES>()
    {
        *account_slot = *request.account;
        *tag_slot = [VERSION, request.profile.as_byte()];
        *gen_slot = request.generation.to_le_bytes();
        *pk_slot = *public_key;
        *next_slot = *request.next_commitment;
    }
}

/// Computes `mu` and verifies the ML-DSA-65 signature against `header`.
fn verify_signature_with_header(
    header: HeaderRef<'_>,
    signature: &[u8; SIGNATURE_BYTES],
    payload: &Payload<'_>,
    scratch: &mut VerifyScratch,
) -> Result<(), VerifyError> {
    let mut mu = [0_u8; bittensor_crypto::mldsa::MU_BYTES];
    compute_mu(header, payload, &mut mu)
        .map_err(|FeedError::TooLarge| VerifyError::PayloadTooLarge)?;
    if bittensor_crypto::mldsa::verify_mu(header.public_key(), &mu, signature, scratch) {
        Ok(())
    } else {
        Err(VerifyError::InvalidSignature)
    }
}
