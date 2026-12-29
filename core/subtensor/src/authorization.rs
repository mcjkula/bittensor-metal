//! Subtensor Release 499 authorization profiles, descriptors, commitments, identities,
//! deterministic recovery, `tao_`/`bth2_` receiving addresses, and `BTHMSG01` message envelopes.
//!
//! Each cryptographic family lives in its own submodule (`hashed`, `mldsa`, `falcon`, `receiving`,
//! `message`, `pq_descriptor`) so linking classical Hashed v1 retains zero post-quantum code and
//! linking ML-DSA-65 retains zero Falcon code (and vice versa).

use core::error::Error;
use core::fmt;

use bittensor_crypto::{bip39, ss58, wipe};
use bittensor_runtime::extrinsic;
use zeroize::{Zeroize, ZeroizeOnDrop};

pub mod falcon;
pub mod hashed;
pub mod message;
pub mod mldsa;
pub mod pq_descriptor;
pub mod receiving;
#[cfg(test)]
mod tests;

use crate::authorization::hashed::DescriptorError;
use crate::authorization::pq_descriptor::{PqDescriptor, PqDescriptorError, PqProfile};

/// Bytes of a permanent 32-byte account identifier.
pub const ACCOUNT_ID_BYTES: usize = ss58::ACCOUNT_ID_BYTES;

/// Bytes of a master or per-generation derived seed.
pub const MASTER_SEED_BYTES: usize = 32;

/// Placeholder `MultiSignature::Ed25519` carrier bytes required on every post-quantum extrinsic.
///
/// The actual post-quantum signature travels inside `MultiAddress::Raw`; this carrier is never
/// verified as an Ed25519 signature.
pub const CARRIER_SIGNATURE: [u8; 64] = [0x4D; 64];

/// Protocol ceiling for unshortened authorization signing payloads (`16 MiB`).
pub const MAX_PAYLOAD_BYTES: usize = extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES;

/// Post-quantum HKDF transaction key role byte (`0`).
pub const ROLE_TRANSACTION: u8 = 0;

/// Maximum deterministic derivation attempts (`0..256`) searched for a fixed post-quantum account
/// whose permanent account identifier rejects legacy Curve25519 public keys.
pub const MAX_STATELESS_KEY_ATTEMPTS: u64 = 256;

/// SDK `crypto_type` code for Hashed v1 `sr25519`.
pub const SDK_CRYPTO_HASHED_SR25519: u8 = 4;

/// SDK `crypto_type` code for Hashed v1 `Ed25519`.
pub const SDK_CRYPTO_HASHED_ED25519: u8 = 6;

/// SDK `crypto_type` code for rotating ML-DSA-65.
pub const SDK_CRYPTO_MLDSA65_ROTATING: u8 = 7;

/// SDK `crypto_type` code for fixed ML-DSA-65.
pub const SDK_CRYPTO_MLDSA65_FIXED: u8 = 8;

/// SDK `crypto_type` code for fixed Falcon-512.
pub const SDK_CRYPTO_FALCON512_FIXED: u8 = 9;

/// SDK `crypto_type` code for rotating Falcon-512.
pub const SDK_CRYPTO_FALCON512_ROTATING: u8 = 10;

/// SDK `crypto_type` code for fixed Falcon-1024.
pub const SDK_CRYPTO_FALCON1024_FIXED: u8 = 11;

/// SDK `crypto_type` code for rotating Falcon-1024.
pub const SDK_CRYPTO_FALCON1024_ROTATING: u8 = 12;

/// Registration tag for Hashed v1 classical descriptors (`0`).
const REGISTRATION_TAG_CLASSICAL: u8 = 0;

/// Registration tag for ML-DSA-65 descriptors (`1`).
const REGISTRATION_TAG_MLDSA65: u8 = 1;

/// Registration tag for Falcon descriptors (`2`).
const REGISTRATION_TAG_FALCON: u8 = 2;

/// Encoded byte length of `RegistrationDescriptor::Classical`: tag (`1`) + descriptor (`34`).
pub const CLASSICAL_REGISTRATION_BYTES: usize = 1 + hashed::DESCRIPTOR_BYTES;

/// Encoded byte length of `RegistrationDescriptor::{MlDsa65, Falcon}`: tag (`1`) + descriptor (`66`).
pub const PQ_REGISTRATION_BYTES: usize = 1 + pq_descriptor::DESCRIPTOR_BYTES;

/// Bytes of entropy encoded by a 24-word BIP-39 mnemonic (`256` bits).
const BIP39_24_WORD_ENTROPY_BYTES: usize = bip39::MAX_ENTROPY_BYTES;

/// Rotation policy of an authorization profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RotationMode {
    /// Stateless registration-free fixed-key profile (`generation == 0`, `next == current`).
    Fixed,
    /// Registered rotating profile (`generation` advances by `1`, `next != current`).
    Rotating,
}

/// All eight Subtensor Release 499 rotating and fixed authorization profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Profile {
    /// Hashed v1 `sr25519` (version `1`, scheme `1`, SDK `4`, `106 B` proof).
    HashedSr25519,
    /// Hashed v1 `Ed25519` (version `1`, scheme `3`, SDK `6`, `106 B` proof).
    HashedEd25519,
    /// Rotating ML-DSA-65 (version `2`, algorithm `4`, SDK `7`, `5,367 B` proof).
    MlDsa65Rotating,
    /// Fixed ML-DSA-65 (version `2`, algorithm `5`, SDK `8`, `5,367 B` proof).
    MlDsa65Fixed,
    /// Rotating Falcon-512 (version `2`, algorithm `6`, SDK `10`, `1,669 B` proof).
    Falcon512Rotating,
    /// Fixed Falcon-512 (version `2`, algorithm `7`, SDK `9`, `1,669 B` proof).
    Falcon512Fixed,
    /// Rotating Falcon-1024 (version `2`, algorithm `8`, SDK `12`, `3,179 B` proof).
    Falcon1024Rotating,
    /// Fixed Falcon-1024 (version `2`, algorithm `9`, SDK `11`, `3,179 B` proof).
    Falcon1024Fixed,
}

impl Profile {
    /// Parses a wire `(version, scheme_or_algorithm)` pair into one of the eight profiles.
    #[must_use]
    pub const fn parse_version_and_tag(version: u8, tag: u8) -> Option<Self> {
        match (version, tag) {
            (hashed::VERSION, hashed::SR25519_SCHEME_TAG) => Some(Self::HashedSr25519),
            (hashed::VERSION, hashed::ED25519_SCHEME_TAG) => Some(Self::HashedEd25519),
            (pq_descriptor::VERSION, pq_descriptor::MLDSA_ROTATING_TAG) => {
                Some(Self::MlDsa65Rotating)
            }
            (pq_descriptor::VERSION, pq_descriptor::MLDSA_FIXED_TAG) => Some(Self::MlDsa65Fixed),
            (pq_descriptor::VERSION, pq_descriptor::FALCON_512_ROTATING_TAG) => {
                Some(Self::Falcon512Rotating)
            }
            (pq_descriptor::VERSION, pq_descriptor::FALCON_512_FIXED_TAG) => {
                Some(Self::Falcon512Fixed)
            }
            (pq_descriptor::VERSION, pq_descriptor::FALCON_1024_ROTATING_TAG) => {
                Some(Self::Falcon1024Rotating)
            }
            (pq_descriptor::VERSION, pq_descriptor::FALCON_1024_FIXED_TAG) => {
                Some(Self::Falcon1024Fixed)
            }
            _ => None,
        }
    }

    /// Parses an upstream Subtensor SDK `crypto_type` byte (`4`, `6`, `7..=12`).
    #[must_use]
    pub const fn parse_sdk_crypto_type(crypto_type: u8) -> Option<Self> {
        match crypto_type {
            SDK_CRYPTO_HASHED_SR25519 => Some(Self::HashedSr25519),
            SDK_CRYPTO_HASHED_ED25519 => Some(Self::HashedEd25519),
            SDK_CRYPTO_MLDSA65_ROTATING => Some(Self::MlDsa65Rotating),
            SDK_CRYPTO_MLDSA65_FIXED => Some(Self::MlDsa65Fixed),
            SDK_CRYPTO_FALCON512_FIXED => Some(Self::Falcon512Fixed),
            SDK_CRYPTO_FALCON512_ROTATING => Some(Self::Falcon512Rotating),
            SDK_CRYPTO_FALCON1024_FIXED => Some(Self::Falcon1024Fixed),
            SDK_CRYPTO_FALCON1024_ROTATING => Some(Self::Falcon1024Rotating),
            _ => None,
        }
    }

    /// Returns the wire version byte (`1` for Hashed v1, `2` for post-quantum).
    #[must_use]
    pub const fn version(self) -> u8 {
        match self {
            Self::HashedSr25519 | Self::HashedEd25519 => hashed::VERSION,
            Self::MlDsa65Rotating
            | Self::MlDsa65Fixed
            | Self::Falcon512Rotating
            | Self::Falcon512Fixed
            | Self::Falcon1024Rotating
            | Self::Falcon1024Fixed => pq_descriptor::VERSION,
        }
    }

    /// Returns the wire scheme or algorithm byte (`1`, `3`, `4..=9`).
    #[must_use]
    pub const fn wire_tag(self) -> u8 {
        match self {
            Self::HashedSr25519 => hashed::SR25519_SCHEME_TAG,
            Self::HashedEd25519 => hashed::ED25519_SCHEME_TAG,
            Self::MlDsa65Rotating => pq_descriptor::MLDSA_ROTATING_TAG,
            Self::MlDsa65Fixed => pq_descriptor::MLDSA_FIXED_TAG,
            Self::Falcon512Rotating => pq_descriptor::FALCON_512_ROTATING_TAG,
            Self::Falcon512Fixed => pq_descriptor::FALCON_512_FIXED_TAG,
            Self::Falcon1024Rotating => pq_descriptor::FALCON_1024_ROTATING_TAG,
            Self::Falcon1024Fixed => pq_descriptor::FALCON_1024_FIXED_TAG,
        }
    }

    /// Returns the upstream Subtensor SDK `crypto_type` byte (`4`, `6`, `7..=12`).
    #[must_use]
    pub const fn sdk_crypto_type(self) -> u8 {
        match self {
            Self::HashedSr25519 => SDK_CRYPTO_HASHED_SR25519,
            Self::HashedEd25519 => SDK_CRYPTO_HASHED_ED25519,
            Self::MlDsa65Rotating => SDK_CRYPTO_MLDSA65_ROTATING,
            Self::MlDsa65Fixed => SDK_CRYPTO_MLDSA65_FIXED,
            Self::Falcon512Fixed => SDK_CRYPTO_FALCON512_FIXED,
            Self::Falcon512Rotating => SDK_CRYPTO_FALCON512_ROTATING,
            Self::Falcon1024Fixed => SDK_CRYPTO_FALCON1024_FIXED,
            Self::Falcon1024Rotating => SDK_CRYPTO_FALCON1024_ROTATING,
        }
    }

    /// Returns whether this profile is rotating or fixed.
    #[must_use]
    pub const fn rotation_mode(self) -> RotationMode {
        match self {
            Self::HashedSr25519
            | Self::HashedEd25519
            | Self::MlDsa65Rotating
            | Self::Falcon512Rotating
            | Self::Falcon1024Rotating => RotationMode::Rotating,
            Self::MlDsa65Fixed | Self::Falcon512Fixed | Self::Falcon1024Fixed => {
                RotationMode::Fixed
            }
        }
    }

    /// Returns whether this profile rotates its signing key after every transaction.
    #[must_use]
    pub const fn is_rotating(self) -> bool {
        matches!(self.rotation_mode(), RotationMode::Rotating)
    }

    /// Returns whether this profile is a fixed stateless off-curve profile.
    #[must_use]
    pub const fn is_fixed(self) -> bool {
        matches!(self.rotation_mode(), RotationMode::Fixed)
    }

    /// Returns whether this profile requires [`CARRIER_SIGNATURE`] in `MultiSignature::Ed25519`.
    #[must_use]
    pub const fn uses_carrier_signature(self) -> bool {
        self.version() == pq_descriptor::VERSION
    }

    /// Returns the encoded descriptor length in bytes (`34` or `66`).
    #[must_use]
    pub const fn descriptor_bytes(self) -> usize {
        match self {
            Self::HashedSr25519 | Self::HashedEd25519 => hashed::DESCRIPTOR_BYTES,
            Self::MlDsa65Rotating
            | Self::MlDsa65Fixed
            | Self::Falcon512Rotating
            | Self::Falcon512Fixed
            | Self::Falcon1024Rotating
            | Self::Falcon1024Fixed => pq_descriptor::DESCRIPTOR_BYTES,
        }
    }

    /// Returns the encoded header length in bytes (`106`, `1,003`, `1,899`, or `2,058`).
    #[must_use]
    pub const fn header_bytes(self) -> usize {
        match self {
            Self::HashedSr25519 | Self::HashedEd25519 => hashed::SIGNER_ADDRESS_BYTES,
            Self::MlDsa65Rotating | Self::MlDsa65Fixed => PqProfile::MlDsaRotating.header_bytes(),
            Self::Falcon512Rotating | Self::Falcon512Fixed => {
                PqProfile::Falcon512Rotating.header_bytes()
            }
            Self::Falcon1024Rotating | Self::Falcon1024Fixed => {
                PqProfile::Falcon1024Rotating.header_bytes()
            }
        }
    }

    /// Returns the encoded `MultiAddress::Raw` proof length in bytes
    /// (`106`, `1,669`, `3,179`, or `5,367`).
    #[must_use]
    pub const fn proof_bytes(self) -> usize {
        match self {
            Self::HashedSr25519 | Self::HashedEd25519 => hashed::SIGNER_ADDRESS_BYTES,
            Self::MlDsa65Rotating | Self::MlDsa65Fixed => PqProfile::MlDsaRotating.proof_bytes(),
            Self::Falcon512Rotating | Self::Falcon512Fixed => {
                PqProfile::Falcon512Rotating.proof_bytes()
            }
            Self::Falcon1024Rotating | Self::Falcon1024Fixed => {
                PqProfile::Falcon1024Rotating.proof_bytes()
            }
        }
    }

    /// Returns the commitment length in bytes (`32` for Hashed v1, `64` for post-quantum).
    #[must_use]
    pub const fn commitment_bytes(self) -> usize {
        match self {
            Self::HashedSr25519 | Self::HashedEd25519 => hashed::COMMITMENT_BYTES,
            Self::MlDsa65Rotating
            | Self::MlDsa65Fixed
            | Self::Falcon512Rotating
            | Self::Falcon512Fixed
            | Self::Falcon1024Rotating
            | Self::Falcon1024Fixed => pq_descriptor::COMMITMENT_BYTES,
        }
    }
}

/// Reasons a 24-word post-quantum BIP-39 mnemonic fails recovery into a [`MasterSeed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqMnemonicError {
    /// The mnemonic is malformed, has an unknown word, or fails its BIP-39 checksum.
    InvalidMnemonic(bip39::MnemonicError),
    /// Post-quantum wallets require a 24-word (`256`-bit entropy) BIP-39 mnemonic.
    Requires24Words,
}

impl From<bip39::MnemonicError> for PqMnemonicError {
    // laws: unverified -- wraps foreign bittensor_crypto BIP-39 mnemonic error type
    fn from(source: bip39::MnemonicError) -> Self {
        Self::InvalidMnemonic(source)
    }
}

impl fmt::Display for PqMnemonicError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidMnemonic(_) => "post-quantum BIP-39 mnemonic failed validation",
            Self::Requires24Words => "post-quantum recovery requires a 24-word BIP-39 mnemonic",
        })
    }
}

impl Error for PqMnemonicError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidMnemonic(source) => Some(source),
            Self::Requires24Words => None,
        }
    }
}

/// A 32-byte master recovery seed wiped on drop with a redacted `Debug` representation.
///
/// The type is neither `Clone` nor `PartialEq`.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct MasterSeed {
    /// Secret 32-byte master seed.
    bytes: [u8; MASTER_SEED_BYTES],
}

const _: () = assert!(
    size_of::<MasterSeed>() == MASTER_SEED_BYTES && align_of::<MasterSeed>() == 1,
    "MasterSeed has exact 32-byte wire layout"
);

impl MasterSeed {
    /// The all-zero master seed, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0_u8; MASTER_SEED_BYTES] };

    // laws: unverified -- derives master seed through foreign bittensor_crypto BIP-39
    /// Derives a Hashed v1 master seed from a Substrate BIP-39 mnemonic and passphrase
    /// (`substrate-bip39` entropy-keyed PBKDF2-HMAC-SHA-512, first 32 bytes).
    pub fn derive_from_substrate_mnemonic(
        mnemonic: &[u8],
        passphrase: &[u8],
        output: &mut Self,
    ) -> Result<(), bip39::MnemonicError> {
        bip39::mnemonic_to_mini_secret(mnemonic, passphrase, &mut output.bytes)
    }

    // laws: unverified -- derives master seed through foreign bittensor_crypto BIP-39
    /// Derives a post-quantum master seed from a standard 24-word BIP-39 mnemonic and
    /// passphrase (`PBKDF2-HMAC-SHA-512(phrase, b"mnemonic" || passphrase, 2048)[..32]`).
    ///
    /// Rejects 12-, 15-, 18-, and 21-word mnemonics with [`PqMnemonicError::Requires24Words`].
    pub fn derive_from_pq_mnemonic(
        mnemonic: &[u8],
        passphrase: &[u8],
        output: &mut Self,
    ) -> Result<(), PqMnemonicError> {
        let mut entropy = SecretArray::<BIP39_24_WORD_ENTROPY_BYTES>::ZERO;
        let entropy_len = bip39::mnemonic_to_entropy(mnemonic, &mut entropy.bytes)
            .map_err(PqMnemonicError::InvalidMnemonic)?;
        if entropy_len != BIP39_24_WORD_ENTROPY_BYTES {
            return Err(PqMnemonicError::Requires24Words);
        }
        let mut seed64 = SecretArray::<{ bip39::SEED_BYTES }>::ZERO;
        bip39::standard_seed(mnemonic, passphrase, &mut seed64.bytes)
            .map_err(PqMnemonicError::InvalidMnemonic)?;
        pq_descriptor::copy_bytes(&mut output.bytes, &seed64.bytes);
        Ok(())
    }

    /// Exposes the 32-byte master seed to a key-derivation primitive.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; MASTER_SEED_BYTES] {
        &self.bytes
    }

    /// Copies `bytes` into this master seed in place.
    pub const fn fill(&mut self, bytes: &[u8; MASTER_SEED_BYTES]) {
        self.bytes = *bytes;
    }

    // laws: unverified -- lends mutable reference into internal secret storage
    /// Exposes the 32-byte master seed mutably for in-place initialization.
    pub const fn expose_secret_mut(&mut self) -> &mut [u8; MASTER_SEED_BYTES] {
        &mut self.bytes
    }
}

impl Zeroize for MasterSeed {
    // laws: unverified -- wipes master seed bytes through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for MasterSeed {
    // laws: unverified -- wipes master seed bytes on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for MasterSeed {}

impl fmt::Debug for MasterSeed {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MasterSeed(<redacted>)")
    }
}

/// A 32-byte per-generation derived key seed wiped on drop with a redacted `Debug` output.
///
/// The type is neither `Clone` nor `PartialEq`.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct DerivedSeed {
    /// Secret 32-byte per-generation seed.
    bytes: [u8; MASTER_SEED_BYTES],
}

const _: () = assert!(
    size_of::<DerivedSeed>() == MASTER_SEED_BYTES && align_of::<DerivedSeed>() == 1,
    "DerivedSeed has exact 32-byte wire layout"
);

impl DerivedSeed {
    /// The all-zero derived seed, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0_u8; MASTER_SEED_BYTES] };

    /// Exposes the 32-byte derived seed to a keygen or signing primitive.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; MASTER_SEED_BYTES] {
        &self.bytes
    }

    /// Copies `bytes` into this derived seed in place.
    pub const fn fill(&mut self, bytes: &[u8; MASTER_SEED_BYTES]) {
        self.bytes = *bytes;
    }

    // laws: unverified -- lends mutable reference into internal secret storage
    /// Exposes the 32-byte derived seed mutably for in-place derivation.
    pub const fn expose_secret_mut(&mut self) -> &mut [u8; MASTER_SEED_BYTES] {
        &mut self.bytes
    }
}

impl Zeroize for DerivedSeed {
    // laws: unverified -- wipes derived seed bytes through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for DerivedSeed {
    // laws: unverified -- wipes derived seed bytes on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for DerivedSeed {}

impl fmt::Debug for DerivedSeed {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DerivedSeed(<redacted>)")
    }
}

/// Internal zeroize-on-drop byte array for transient secret intermediates.
#[clippy::has_significant_drop]
struct SecretArray<const N: usize> {
    /// Transient secret bytes.
    bytes: [u8; N],
}

impl<const N: usize> SecretArray<N> {
    /// All-zero secret array.
    const ZERO: Self = Self { bytes: [0_u8; N] };
}

impl<const N: usize> Zeroize for SecretArray<N> {
    // laws: unverified -- wipes transient secret array through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl<const N: usize> Drop for SecretArray<N> {
    // laws: unverified -- wipes transient secret array on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl<const N: usize> ZeroizeOnDrop for SecretArray<N> {}

/// SCALE-tagged registration descriptor passed to `HashedAccounts::register`.
///
/// Variant tags: `0 => Classical`, `1 => MlDsa65`, `2 => Falcon`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RegistrationDescriptor {
    /// Tag `0`: 34-byte Hashed v1 classical descriptor.
    Classical(hashed::Descriptor),
    /// Tag `1`: 66-byte ML-DSA-65 descriptor.
    MlDsa65(PqDescriptor),
    /// Tag `2`: 66-byte Falcon-512 or Falcon-1024 descriptor.
    Falcon(PqDescriptor),
}

/// Reasons a [`RegistrationDescriptor`] fails encoding or decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationError {
    /// The embedded Hashed v1 descriptor is invalid.
    InvalidHashedDescriptor(DescriptorError),
    /// The input slice is empty or has the wrong length for its variant tag.
    InvalidLength,
    /// The embedded post-quantum descriptor is invalid.
    InvalidPqDescriptor(PqDescriptorError),
    /// The caller output buffer is shorter than `required` bytes.
    OutputTooSmall {
        /// Exact byte length required (`35` or `67`).
        required: usize,
    },
    /// The inner descriptor's profile family does not match its outer registration tag.
    ProfileMismatch,
    /// The leading variant tag is not `0`, `1`, or `2`.
    UnknownTag,
}

impl From<DescriptorError> for RegistrationError {
    fn from(source: DescriptorError) -> Self {
        Self::InvalidHashedDescriptor(source)
    }
}

impl From<PqDescriptorError> for RegistrationError {
    fn from(source: PqDescriptorError) -> Self {
        Self::InvalidPqDescriptor(source)
    }
}

impl fmt::Display for RegistrationError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidHashedDescriptor(_) => {
                f.write_str("embedded Hashed v1 registration descriptor is invalid")
            }
            Self::InvalidLength => {
                f.write_str("registration descriptor length does not match variant tag")
            }
            Self::InvalidPqDescriptor(_) => {
                f.write_str("embedded post-quantum registration descriptor is invalid")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "registration descriptor output buffer requires {required} bytes")
            }
            Self::ProfileMismatch => {
                f.write_str("registration descriptor profile disagrees with outer variant tag")
            }
            Self::UnknownTag => f.write_str("registration descriptor variant tag is unsupported"),
        }
    }
}

impl Error for RegistrationError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidHashedDescriptor(source) => Some(source),
            Self::InvalidPqDescriptor(source) => Some(source),
            Self::InvalidLength
            | Self::OutputTooSmall { required: _ }
            | Self::ProfileMismatch
            | Self::UnknownTag => None,
        }
    }
}

impl RegistrationDescriptor {
    /// Constructs a [`RegistrationDescriptor`] from a validated [`PqDescriptor`], routing
    /// ML-DSA-65 profiles to `MlDsa65` (`1`) and Falcon profiles to `Falcon` (`2`).
    #[must_use]
    pub const fn from_pq(descriptor: &PqDescriptor) -> Self {
        if descriptor.profile().is_falcon() {
            Self::Falcon(*descriptor)
        } else {
            Self::MlDsa65(*descriptor)
        }
    }

    // laws: unverified -- splits tag byte via slice::split_first and decodes inner descriptor
    /// Decodes a SCALE-encoded [`RegistrationDescriptor`] from `bytes`.
    pub fn decode(bytes: &[u8]) -> Result<Self, RegistrationError> {
        let Some((&tag, body)) = bytes.split_first() else {
            return Err(RegistrationError::InvalidLength);
        };
        match tag {
            REGISTRATION_TAG_CLASSICAL => {
                if body.len() != hashed::DESCRIPTOR_BYTES {
                    return Err(RegistrationError::InvalidLength);
                }
                let descriptor = hashed::Descriptor::decode(body)
                    .map_err(RegistrationError::InvalidHashedDescriptor)?;
                Ok(Self::Classical(descriptor))
            }
            REGISTRATION_TAG_MLDSA65 => {
                if body.len() != pq_descriptor::DESCRIPTOR_BYTES {
                    return Err(RegistrationError::InvalidLength);
                }
                let descriptor =
                    PqDescriptor::decode(body).map_err(RegistrationError::InvalidPqDescriptor)?;
                if !descriptor.profile().is_mldsa() {
                    return Err(RegistrationError::ProfileMismatch);
                }
                Ok(Self::MlDsa65(descriptor))
            }
            REGISTRATION_TAG_FALCON => {
                if body.len() != pq_descriptor::DESCRIPTOR_BYTES {
                    return Err(RegistrationError::InvalidLength);
                }
                let descriptor =
                    PqDescriptor::decode(body).map_err(RegistrationError::InvalidPqDescriptor)?;
                if !descriptor.profile().is_falcon() {
                    return Err(RegistrationError::ProfileMismatch);
                }
                Ok(Self::Falcon(descriptor))
            }
            _ => Err(RegistrationError::UnknownTag),
        }
    }

    /// Returns the exact encoded length (`35` for classical, `67` for post-quantum).
    #[must_use]
    pub const fn encoded_len(&self) -> usize {
        match self {
            Self::Classical(_) => CLASSICAL_REGISTRATION_BYTES,
            Self::MlDsa65(_) | Self::Falcon(_) => PQ_REGISTRATION_BYTES,
        }
    }

    // laws: unverified -- splits mutable output via split_at_mut_checked and copies bytes
    /// Encodes this registration descriptor into `output` and returns the bytes written.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, RegistrationError> {
        let required = self.encoded_len();
        let Some((target, _)) = output.split_at_mut_checked(required) else {
            return Err(RegistrationError::OutputTooSmall { required });
        };
        let Some((tag_slot, body_slot)) = target.split_first_mut() else {
            return Err(RegistrationError::OutputTooSmall { required });
        };
        match self {
            Self::Classical(desc) => {
                *tag_slot = REGISTRATION_TAG_CLASSICAL;
                pq_descriptor::copy_bytes(body_slot, &desc.encode());
            }
            Self::MlDsa65(desc) => {
                if !desc.profile().is_mldsa() {
                    return Err(RegistrationError::ProfileMismatch);
                }
                *tag_slot = REGISTRATION_TAG_MLDSA65;
                pq_descriptor::copy_bytes(body_slot, &desc.encode());
            }
            Self::Falcon(desc) => {
                if !desc.profile().is_falcon() {
                    return Err(RegistrationError::ProfileMismatch);
                }
                *tag_slot = REGISTRATION_TAG_FALCON;
                pq_descriptor::copy_bytes(body_slot, &desc.encode());
            }
        }
        Ok(required)
    }
}
