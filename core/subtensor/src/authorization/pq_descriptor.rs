//! Post-quantum authorization descriptor and profile vocabulary shared by ML-DSA-65 and Falcon.
//!
//! Spec: `subtensor-hashed::mldsa::Descriptor` (`version = 2`, 66 bytes) and profile-specific
//! account-identifier domains (`bittensor/ms/v2/account` and `bittensor/falcon/v1/account`).

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::{curve25519, ss58};

/// Wire version of every post-quantum authorization descriptor, header, and proof.
pub const VERSION: u8 = 2;

/// Bytes of an encoded post-quantum descriptor: `version(1) || algorithm(1) || commitment(64)`.
pub const DESCRIPTOR_BYTES: usize = 66;

/// Bytes of a post-quantum public-key commitment (`SHAKE256` output width).
pub const COMMITMENT_BYTES: usize = 64;

/// Account-identifier domain for ML-DSA-65 descriptors (profiles `4` and `5`).
pub const MLDSA_ACCOUNT_DOMAIN: &[u8] = b"bittensor/ms/v2/account";

/// Account-identifier domain for Falcon-512 and Falcon-1024 descriptors (profiles `6` through `9`).
pub const FALCON_ACCOUNT_DOMAIN: &[u8] = b"bittensor/falcon/v1/account";

/// Wire algorithm tag for rotating ML-DSA-65.
pub const MLDSA_ROTATING_TAG: u8 = 4;

/// Wire algorithm tag for fixed ML-DSA-65.
pub const MLDSA_FIXED_TAG: u8 = 5;

/// Wire algorithm tag for rotating Falcon-512.
pub const FALCON_512_ROTATING_TAG: u8 = 6;

/// Wire algorithm tag for fixed Falcon-512.
pub const FALCON_512_FIXED_TAG: u8 = 7;

/// Wire algorithm tag for rotating Falcon-1024.
pub const FALCON_1024_ROTATING_TAG: u8 = 8;

/// Wire algorithm tag for fixed Falcon-1024.
pub const FALCON_1024_FIXED_TAG: u8 = 9;

/// Bytes of an ML-DSA-65 public key.
const MLDSA_PUBLIC_KEY_BYTES: usize = 1_952;

/// Bytes of an ML-DSA-65 signature.
const MLDSA_SIGNATURE_BYTES: usize = 3_309;

/// Bytes of a Falcon-512 public key.
const FALCON_512_PUBLIC_KEY_BYTES: usize = 897;

/// Bytes of a Falcon-512 signature.
const FALCON_512_SIGNATURE_BYTES: usize = 666;

/// Bytes of a Falcon-1024 public key.
const FALCON_1024_PUBLIC_KEY_BYTES: usize = 1_793;

/// Bytes of a Falcon-1024 signature.
const FALCON_1024_SIGNATURE_BYTES: usize = 1_280;

/// Fixed prefix bytes before `public_key` and `next_commitment` in a post-quantum header:
/// `account(32) || version(1) || algorithm(1) || generation(8)`.
pub(crate) const HEADER_PREFIX_BYTES: usize = 42;

/// Fixed non-key bytes in a post-quantum header: `HEADER_PREFIX_BYTES + COMMITMENT_BYTES`.
const HEADER_FIXED_BYTES: usize = HEADER_PREFIX_BYTES + COMMITMENT_BYTES;

const _: () = assert!(
    DESCRIPTOR_BYTES == 2 + COMMITMENT_BYTES && HEADER_FIXED_BYTES == 106,
    "post-quantum descriptor and header fixed sizes match Subtensor wire layouts"
);

/// Post-quantum authorization profile carried in a version-2 descriptor or proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum PqProfile {
    /// Rotating ML-DSA-65 account (wire tag `4`, registered).
    MlDsaRotating = MLDSA_ROTATING_TAG,
    /// Fixed ML-DSA-65 account (wire tag `5`, stateless off-curve).
    MlDsaFixed = MLDSA_FIXED_TAG,
    /// Rotating Falcon-512 account (wire tag `6`, registered).
    Falcon512Rotating = FALCON_512_ROTATING_TAG,
    /// Fixed Falcon-512 account (wire tag `7`, stateless off-curve).
    Falcon512Fixed = FALCON_512_FIXED_TAG,
    /// Rotating Falcon-1024 account (wire tag `8`, registered).
    Falcon1024Rotating = FALCON_1024_ROTATING_TAG,
    /// Fixed Falcon-1024 account (wire tag `9`, stateless off-curve).
    Falcon1024Fixed = FALCON_1024_FIXED_TAG,
}

const _: () = assert!(size_of::<PqProfile>() == 1, "PqProfile has single-byte wire layout");

impl PqProfile {
    /// Parses a post-quantum wire algorithm byte into a [`PqProfile`].
    #[must_use]
    pub const fn parse(byte: u8) -> Option<Self> {
        match byte {
            MLDSA_ROTATING_TAG => Some(Self::MlDsaRotating),
            MLDSA_FIXED_TAG => Some(Self::MlDsaFixed),
            FALCON_512_ROTATING_TAG => Some(Self::Falcon512Rotating),
            FALCON_512_FIXED_TAG => Some(Self::Falcon512Fixed),
            FALCON_1024_ROTATING_TAG => Some(Self::Falcon1024Rotating),
            FALCON_1024_FIXED_TAG => Some(Self::Falcon1024Fixed),
            _ => None,
        }
    }

    /// Returns the wire algorithm tag of this profile.
    #[must_use]
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::MlDsaRotating => MLDSA_ROTATING_TAG,
            Self::MlDsaFixed => MLDSA_FIXED_TAG,
            Self::Falcon512Rotating => FALCON_512_ROTATING_TAG,
            Self::Falcon512Fixed => FALCON_512_FIXED_TAG,
            Self::Falcon1024Rotating => FALCON_1024_ROTATING_TAG,
            Self::Falcon1024Fixed => FALCON_1024_FIXED_TAG,
        }
    }

    /// Returns whether this profile rotates its signing key after every transaction.
    #[must_use]
    pub const fn is_rotating(self) -> bool {
        matches!(self, Self::MlDsaRotating | Self::Falcon512Rotating | Self::Falcon1024Rotating)
    }

    /// Returns whether this profile is a registration-free fixed-key off-curve profile.
    #[must_use]
    pub const fn is_fixed(self) -> bool {
        !self.is_rotating()
    }

    /// Returns whether this profile uses ML-DSA-65.
    #[must_use]
    pub const fn is_mldsa(self) -> bool {
        matches!(self, Self::MlDsaRotating | Self::MlDsaFixed)
    }

    /// Returns whether this profile uses Falcon-512 or Falcon-1024.
    #[must_use]
    pub const fn is_falcon(self) -> bool {
        !self.is_mldsa()
    }

    /// Returns the domain separator used to derive the permanent 32-byte account identifier.
    #[must_use]
    pub const fn account_domain(self) -> &'static [u8] {
        if self.is_mldsa() { MLDSA_ACCOUNT_DOMAIN } else { FALCON_ACCOUNT_DOMAIN }
    }

    /// Returns the encoded public-key length in bytes for this profile.
    #[must_use]
    pub const fn public_key_bytes(self) -> usize {
        match self {
            Self::MlDsaRotating | Self::MlDsaFixed => MLDSA_PUBLIC_KEY_BYTES,
            Self::Falcon512Rotating | Self::Falcon512Fixed => FALCON_512_PUBLIC_KEY_BYTES,
            Self::Falcon1024Rotating | Self::Falcon1024Fixed => FALCON_1024_PUBLIC_KEY_BYTES,
        }
    }

    /// Returns the encoded signature length in bytes for this profile.
    #[must_use]
    pub const fn signature_bytes(self) -> usize {
        match self {
            Self::MlDsaRotating | Self::MlDsaFixed => MLDSA_SIGNATURE_BYTES,
            Self::Falcon512Rotating | Self::Falcon512Fixed => FALCON_512_SIGNATURE_BYTES,
            Self::Falcon1024Rotating | Self::Falcon1024Fixed => FALCON_1024_SIGNATURE_BYTES,
        }
    }

    /// Returns the encoded header length in bytes for this profile.
    #[must_use]
    pub const fn header_bytes(self) -> usize {
        HEADER_FIXED_BYTES + self.public_key_bytes()
    }

    /// Returns the encoded `MultiAddress::Raw` proof length in bytes for this profile.
    #[must_use]
    pub const fn proof_bytes(self) -> usize {
        self.header_bytes() + self.signature_bytes()
    }
}

/// Reasons a post-quantum descriptor is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqDescriptorError {
    /// The encoded descriptor does not have length [`DESCRIPTOR_BYTES`] (`66`).
    InvalidLength,
    /// A fixed-key profile's derived account decodes as a legacy Curve25519 public key.
    LegacyPublicKeyAccount,
    /// The algorithm tag is not one of the six post-quantum profiles (`4..=9`).
    UnsupportedProfile,
    /// The version byte is not [`VERSION`] (`2`).
    UnsupportedVersion,
    /// The initial commitment is all zero bytes.
    ZeroCommitment,
}

impl fmt::Display for PqDescriptorError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidLength => "post-quantum descriptor length is not 66 bytes",
            Self::LegacyPublicKeyAccount => {
                "fixed post-quantum account collides with a Curve25519 key"
            }
            Self::UnsupportedProfile => "post-quantum descriptor algorithm tag is unsupported",
            Self::UnsupportedVersion => "post-quantum descriptor version is not 2",
            Self::ZeroCommitment => "post-quantum descriptor initial commitment is all zeros",
        })
    }
}

impl Error for PqDescriptorError {}

/// A validated 66-byte post-quantum account descriptor.
///
/// Every instance carries version `2`, a supported [`PqProfile`], a non-zero initial commitment,
/// and for fixed profiles a permanent account identifier that rejects legacy Curve25519 keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PqDescriptor {
    /// Selected post-quantum profile (`4..=9`).
    profile: PqProfile,
    /// Initial 64-byte public-key commitment.
    initial_commitment: [u8; COMMITMENT_BYTES],
}

impl PqDescriptor {
    // laws: unverified -- checks fixed-profile off-curve account via foreign bittensor_crypto
    /// Validates `profile` and `initial_commitment` and constructs a [`PqDescriptor`].
    pub fn try_new(
        profile: PqProfile,
        initial_commitment: &[u8; COMMITMENT_BYTES],
    ) -> Result<Self, PqDescriptorError> {
        if *initial_commitment == [0_u8; COMMITMENT_BYTES] {
            return Err(PqDescriptorError::ZeroCommitment);
        }
        let descriptor = Self { profile, initial_commitment: *initial_commitment };
        if profile.is_fixed() && !curve25519::rejects_legacy_public_keys(&descriptor.account_id()) {
            return Err(PqDescriptorError::LegacyPublicKeyAccount);
        }
        Ok(descriptor)
    }

    // laws: unverified -- splits fixed slices via split_first_chunk and checks curve25519
    /// Parses and validates a 66-byte encoded post-quantum descriptor.
    pub fn decode(bytes: &[u8]) -> Result<Self, PqDescriptorError> {
        let Some((&[version, algorithm], rest)) = bytes.split_first_chunk::<2>() else {
            return Err(PqDescriptorError::InvalidLength);
        };
        let Some((commitment, trailing)) = rest.split_first_chunk::<COMMITMENT_BYTES>() else {
            return Err(PqDescriptorError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(PqDescriptorError::InvalidLength);
        }
        if version != VERSION {
            return Err(PqDescriptorError::UnsupportedVersion);
        }
        let Some(profile) = PqProfile::parse(algorithm) else {
            return Err(PqDescriptorError::UnsupportedProfile);
        };
        Self::try_new(profile, commitment)
    }

    /// Returns this descriptor's post-quantum profile.
    #[must_use]
    pub const fn profile(&self) -> PqProfile {
        self.profile
    }

    /// Borrows this descriptor's 64-byte initial commitment.
    #[must_use]
    pub const fn initial_commitment(&self) -> &[u8; COMMITMENT_BYTES] {
        &self.initial_commitment
    }

    // laws: unverified -- writes fixed wire layout via split_first_chunk_mut and loop copy
    /// Encodes this descriptor into its canonical 66-byte wire representation.
    #[must_use]
    pub fn encode(&self) -> [u8; DESCRIPTOR_BYTES] {
        let mut encoded = [0_u8; DESCRIPTOR_BYTES];
        if let Some((head, tail)) = encoded.split_first_chunk_mut::<2>() {
            *head = [VERSION, self.profile.as_byte()];
            copy_bytes(tail, &self.initial_commitment);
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
            &[self.profile.account_domain(), &encoded],
            &mut account,
        );
        account
    }

    /// Returns whether this descriptor permits transitioning from `current` to `next`.
    #[must_use]
    pub fn accepts_next_commitment(
        &self,
        current: &[u8; COMMITMENT_BYTES],
        next: &[u8; COMMITMENT_BYTES],
    ) -> bool {
        let zero = [0_u8; COMMITMENT_BYTES];
        if *current == zero || *next == zero {
            return false;
        }
        if self.profile.is_rotating() {
            next != current
        } else {
            *current == self.initial_commitment && next == current
        }
    }
}

/// Independently trusted post-quantum authority state against which an authorization proof is
/// verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PqAuthority {
    /// Permanent account descriptor.
    pub descriptor: PqDescriptor,
    /// Active signing generation (`0` for fixed profiles).
    pub generation: u64,
    /// Active 64-byte public-key commitment expected at `generation`.
    pub expected_commitment: [u8; COMMITMENT_BYTES],
}

/// Result of deterministic off-curve derivation for a fixed post-quantum profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixedAccount {
    /// Validated fixed-profile descriptor whose account rejects legacy Curve25519 keys.
    pub descriptor: PqDescriptor,
    /// Deterministic HKDF transaction index in `0..256` that produced `descriptor`.
    pub transaction_index: u64,
}

/// Copies `source` into `destination` byte by byte up to the shorter slice length.
pub(crate) fn copy_bytes(destination: &mut [u8], source: &[u8]) {
    // reason: caller slices match exact fixed field lengths or bound the shorter slice.
    for (slot, byte) in destination.iter_mut().zip(source.iter()) {
        *slot = *byte;
    }
}
