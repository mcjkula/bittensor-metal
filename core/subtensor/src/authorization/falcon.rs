//! Original padded Falcon-512 and Falcon-1024 authorization (`VERSION = 2`, profiles `6..=9`).
//!
//! Spec: `subtensor-hashed::falcon` (`Falcon-512`: `Header = 1,003 B`, `SignerAddress = 1,669 B`;
//! `Falcon-1024`: `Header = 1,899 B`, `SignerAddress = 3,179 B`; `CARRIER_SIGNATURE = [0x4D; 64]`).
//! Commitments bind the exact profile byte (`[2, profile]`), and transaction digests SCALE-prefix
//! `b"bittensor/falcon/v1/tx"` with compact length `0x58`.

use core::error::Error;
use core::fmt;

use bittensor_crypto::falcon::{
    KeygenError, KeygenScratch512, KeygenScratch1024, SecretKey512, SecretKey1024, SignScratch512,
    SignScratch1024, VerifyScratch512, VerifyScratch1024,
};
use bittensor_crypto::hash::hkdf::HkdfSha512;
use bittensor_crypto::hash::keccak::Shake256;
use bittensor_crypto::{ss58, wipe};
use bittensor_runtime::message::{FeedError, Payload};
use bittensor_scale::compact;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::authorization::pq_descriptor::{
    self, FixedAccount, PqAuthority, PqDescriptor, PqDescriptorError, PqProfile,
};
use crate::authorization::{self, DerivedSeed, MasterSeed};

/// Wire version of Falcon descriptors, headers, and signer addresses.
pub const VERSION: u8 = pq_descriptor::VERSION;

/// Wire algorithm tag for rotating Falcon-512.
pub const ROTATING_512_ALGORITHM: u8 = pq_descriptor::FALCON_512_ROTATING_TAG;

/// Wire algorithm tag for fixed Falcon-512.
pub const FIXED_512_ALGORITHM: u8 = pq_descriptor::FALCON_512_FIXED_TAG;

/// Wire algorithm tag for rotating Falcon-1024.
pub const ROTATING_1024_ALGORITHM: u8 = pq_descriptor::FALCON_1024_ROTATING_TAG;

/// Wire algorithm tag for fixed Falcon-1024.
pub const FIXED_1024_ALGORITHM: u8 = pq_descriptor::FALCON_1024_FIXED_TAG;

/// Bytes of an encoded Falcon-512 public key (`897`).
pub const PUBLIC_KEY_BYTES_512: usize = bittensor_crypto::falcon::PUBLIC_KEY_BYTES_512;

/// Bytes of an encoded Falcon-1024 public key (`1,793`).
pub const PUBLIC_KEY_BYTES_1024: usize = bittensor_crypto::falcon::PUBLIC_KEY_BYTES_1024;

/// Bytes of an encoded padded Falcon-512 signature (`666`).
pub const SIGNATURE_BYTES_512: usize = bittensor_crypto::falcon::SIGNATURE_BYTES_512;

/// Bytes of an encoded padded Falcon-1024 signature (`1,280`).
pub const SIGNATURE_BYTES_1024: usize = bittensor_crypto::falcon::SIGNATURE_BYTES_1024;

/// Bytes of a Falcon public-key commitment (`64`).
pub const COMMITMENT_BYTES: usize = pq_descriptor::COMMITMENT_BYTES;

/// Bytes of an encoded Falcon descriptor (`66`).
pub const DESCRIPTOR_BYTES: usize = pq_descriptor::DESCRIPTOR_BYTES;

/// Bytes of an encoded Falcon-512 header (`1,003`).
pub const HEADER_BYTES_512: usize = 1_003;

/// Bytes of an encoded Falcon-1024 header (`1,899`).
pub const HEADER_BYTES_1024: usize = 1_899;

/// Bytes of an encoded Falcon-512 `SignerAddress` carried in `MultiAddress::Raw` (`1,669`).
pub const SIGNER_ADDRESS_BYTES_512: usize = 1_669;

/// Bytes of an encoded Falcon-1024 `SignerAddress` carried in `MultiAddress::Raw` (`3,179`).
pub const SIGNER_ADDRESS_BYTES_1024: usize = 3_179;

/// Bytes of per-signature hedging randomness (`32`).
pub const RANDOMNESS_BYTES: usize = 32;

/// Maximum length in bytes of a Falcon message context string (`255`).
pub const MAX_CONTEXT_BYTES: usize = 255;

/// Account-identifier domain separator for Falcon descriptors.
pub const ACCOUNT_DOMAIN: &[u8] = pq_descriptor::FALCON_ACCOUNT_DOMAIN;

/// Public-key commitment domain separator for Falcon.
pub const KEY_DOMAIN: &[u8] = b"bittensor/falcon/v1/key";

/// Transaction transcript domain separator for Falcon.
pub const TRANSACTION_DOMAIN: &[u8] = b"bittensor/falcon/v1/transaction";

/// Detached and transaction message context for Falcon transactions (22 ASCII bytes).
pub const TRANSACTION_CONTEXT: &[u8] = b"bittensor/falcon/v1/tx";

/// Message digest domain separator for Falcon.
pub const MESSAGE_DOMAIN: &[u8] = b"bittensor/falcon/v1/message";

/// HKDF-SHA-512 salt for Falcon deterministic seed derivation.
pub const DERIVATION_SALT: &[u8] = b"bittensor/falcon/v1/derive";

/// SHAKE256 domain separator for Falcon deterministic key generation (recovery contract).
pub const KEYGEN_DOMAIN: &[u8] = b"bittensor/falcon/v1/keygen";

/// SHAKE256 domain separator for Falcon signing entropy stream.
pub const SIGNING_DOMAIN: &[u8] = b"bittensor/falcon/v1/signing";

/// SCALE-encoded [`TRANSACTION_CONTEXT`]: `Compact(22) || b"bittensor/falcon/v1/tx"`.
const TRANSACTION_CONTEXT_SCALED: &[u8; 23] = b"\x58bittensor/falcon/v1/tx";

/// Bytes of the 64-byte Falcon message digest passed to `HASH_ID_ORIGINAL_FALCON`.
const DIGEST_BYTES: usize = 64;

/// Bytes of the HKDF `info` tuple: `SCALE((2u8, profile: u8, role: u8, index: u64))`.
const DERIVATION_INFO_BYTES: usize = 11;

/// Bytes of the Falcon signing entropy input:
/// `SIGNING_DOMAIN(27) || [2, profile](2) || rnd(32) || binding(64)`.
const SIGNING_STREAM_INPUT_BYTES: usize = 27 + 2 + RANDOMNESS_BYTES + DIGEST_BYTES;

/// Byte offset of `generation` inside a Falcon header.
const GENERATION_OFFSET: usize = 34;

/// Byte offset of `next_commitment` inside a Falcon-512 header.
const NEXT_COMMITMENT_OFFSET_512: usize = pq_descriptor::HEADER_PREFIX_BYTES + PUBLIC_KEY_BYTES_512;

/// Byte offset of `next_commitment` inside a Falcon-1024 header.
const NEXT_COMMITMENT_OFFSET_1024: usize =
    pq_descriptor::HEADER_PREFIX_BYTES + PUBLIC_KEY_BYTES_1024;

const _: () = {
    let [prefix, rest @ ..] = *TRANSACTION_CONTEXT_SCALED;
    assert!(prefix == 22 * 4 && rest.len() == TRANSACTION_CONTEXT.len(), "SCALE tx context");
    assert!(
        HEADER_BYTES_512
            == pq_descriptor::HEADER_PREFIX_BYTES + PUBLIC_KEY_BYTES_512 + COMMITMENT_BYTES
            && SIGNER_ADDRESS_BYTES_512 == HEADER_BYTES_512 + SIGNATURE_BYTES_512
            && HEADER_BYTES_1024
                == pq_descriptor::HEADER_PREFIX_BYTES + PUBLIC_KEY_BYTES_1024 + COMMITMENT_BYTES
            && SIGNER_ADDRESS_BYTES_1024 == HEADER_BYTES_1024 + SIGNATURE_BYTES_1024
            && SIGNING_STREAM_INPUT_BYTES == SIGNING_DOMAIN.len() + 2 + 32 + 64,
        "Falcon-512 and Falcon-1024 wire layouts match subtensor-hashed"
    );
};

/// Falcon authorization profile (`6..=9`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum FalconProfile {
    /// Rotating Falcon-512 (`6`).
    Rotating512 = ROTATING_512_ALGORITHM,
    /// Fixed off-curve Falcon-512 (`7`).
    Fixed512 = FIXED_512_ALGORITHM,
    /// Rotating Falcon-1024 (`8`).
    Rotating1024 = ROTATING_1024_ALGORITHM,
    /// Fixed off-curve Falcon-1024 (`9`).
    Fixed1024 = FIXED_1024_ALGORITHM,
}

const _: () = assert!(size_of::<FalconProfile>() == 1, "FalconProfile has single-byte wire layout");

impl FalconProfile {
    /// Parses a Falcon wire algorithm byte (`6..=9`).
    #[must_use]
    pub const fn parse(byte: u8) -> Option<Self> {
        match byte {
            ROTATING_512_ALGORITHM => Some(Self::Rotating512),
            FIXED_512_ALGORITHM => Some(Self::Fixed512),
            ROTATING_1024_ALGORITHM => Some(Self::Rotating1024),
            FIXED_1024_ALGORITHM => Some(Self::Fixed1024),
            _ => None,
        }
    }

    /// Returns the wire algorithm tag byte.
    #[must_use]
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Rotating512 => ROTATING_512_ALGORITHM,
            Self::Fixed512 => FIXED_512_ALGORITHM,
            Self::Rotating1024 => ROTATING_1024_ALGORITHM,
            Self::Fixed1024 => FIXED_1024_ALGORITHM,
        }
    }

    /// Returns whether this profile rotates after every transaction.
    #[must_use]
    pub const fn is_rotating(self) -> bool {
        matches!(self, Self::Rotating512 | Self::Rotating1024)
    }

    /// Returns whether this profile is fixed and stateless.
    #[must_use]
    pub const fn is_fixed(self) -> bool {
        !self.is_rotating()
    }

    /// Converts this Falcon profile to the shared [`PqProfile`].
    #[must_use]
    pub const fn to_pq_profile(self) -> PqProfile {
        match self {
            Self::Rotating512 => PqProfile::Falcon512Rotating,
            Self::Fixed512 => PqProfile::Falcon512Fixed,
            Self::Rotating1024 => PqProfile::Falcon1024Rotating,
            Self::Fixed1024 => PqProfile::Falcon1024Fixed,
        }
    }
}

/// Rotation mode for Falcon-512 (`6` rotating or `7` fixed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Falcon512Mode {
    /// Registered rotating Falcon-512 (`6`).
    Rotating = ROTATING_512_ALGORITHM,
    /// Stateless off-curve fixed Falcon-512 (`7`).
    Fixed = FIXED_512_ALGORITHM,
}

const _: () = assert!(size_of::<Falcon512Mode>() == 1, "Falcon512Mode has single-byte wire layout");

impl Falcon512Mode {
    /// Parses a Falcon-512 wire algorithm byte (`6` or `7`).
    #[must_use]
    pub const fn parse(byte: u8) -> Option<Self> {
        match byte {
            ROTATING_512_ALGORITHM => Some(Self::Rotating),
            FIXED_512_ALGORITHM => Some(Self::Fixed),
            _ => None,
        }
    }

    /// Returns the wire algorithm byte (`6` or `7`).
    #[must_use]
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Rotating => ROTATING_512_ALGORITHM,
            Self::Fixed => FIXED_512_ALGORITHM,
        }
    }

    /// Converts this Falcon-512 mode to [`FalconProfile`].
    #[must_use]
    pub const fn to_falcon_profile(self) -> FalconProfile {
        match self {
            Self::Rotating => FalconProfile::Rotating512,
            Self::Fixed => FalconProfile::Fixed512,
        }
    }

    /// Converts this Falcon-512 mode to [`PqProfile`].
    #[must_use]
    pub const fn to_pq_profile(self) -> PqProfile {
        self.to_falcon_profile().to_pq_profile()
    }
}

/// Rotation mode for Falcon-1024 (`8` rotating or `9` fixed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Falcon1024Mode {
    /// Registered rotating Falcon-1024 (`8`).
    Rotating = ROTATING_1024_ALGORITHM,
    /// Stateless off-curve fixed Falcon-1024 (`9`).
    Fixed = FIXED_1024_ALGORITHM,
}

const _: () =
    assert!(size_of::<Falcon1024Mode>() == 1, "Falcon1024Mode has single-byte wire layout");

impl Falcon1024Mode {
    /// Parses a Falcon-1024 wire algorithm byte (`8` or `9`).
    #[must_use]
    pub const fn parse(byte: u8) -> Option<Self> {
        match byte {
            ROTATING_1024_ALGORITHM => Some(Self::Rotating),
            FIXED_1024_ALGORITHM => Some(Self::Fixed),
            _ => None,
        }
    }

    /// Returns the wire algorithm byte (`8` or `9`).
    #[must_use]
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Rotating => ROTATING_1024_ALGORITHM,
            Self::Fixed => FIXED_1024_ALGORITHM,
        }
    }

    /// Converts this Falcon-1024 mode to [`FalconProfile`].
    #[must_use]
    pub const fn to_falcon_profile(self) -> FalconProfile {
        match self {
            Self::Rotating => FalconProfile::Rotating1024,
            Self::Fixed => FalconProfile::Fixed1024,
        }
    }

    /// Converts this Falcon-1024 mode to [`PqProfile`].
    #[must_use]
    pub const fn to_pq_profile(self) -> PqProfile {
        self.to_falcon_profile().to_pq_profile()
    }
}

/// Reasons a Falcon header or `SignerAddress` fails parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The input slice does not match the exact fixed wire length.
    InvalidLength,
    /// The algorithm byte does not match the expected Falcon parameter set.
    UnsupportedProfile,
    /// The version byte is not `2`.
    UnsupportedVersion,
}

impl fmt::Display for ParseError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidLength => "Falcon header or signer address length is invalid",
            Self::UnsupportedProfile => "Falcon algorithm tag does not match parameter set",
            Self::UnsupportedVersion => "Falcon version byte is not 2",
        })
    }
}

impl Error for ParseError {}

/// Zero-copy borrowed view over an encoded 1,003-byte Falcon-512 header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Header512Ref<'bytes> {
    /// Raw 1,003-byte wire header.
    bytes: &'bytes [u8; HEADER_BYTES_512],
    /// Parsed Falcon-512 mode (`6` or `7`).
    mode: Falcon512Mode,
}

impl<'bytes> Header512Ref<'bytes> {
    // laws: unverified -- splits fixed 1,003-byte wire header via split_first_chunk
    /// Parses a 1,003-byte Falcon-512 header without allocating.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<HEADER_BYTES_512>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        Self::parse_array(array)
    }

    /// Borrows the complete 1,003-byte wire header.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; HEADER_BYTES_512] {
        self.bytes
    }

    // laws: unverified -- borrows fixed leading account chunk via split_first_chunk
    /// Borrows the 32-byte permanent account identifier.
    #[must_use]
    pub fn account(self) -> &'bytes [u8; ss58::ACCOUNT_ID_BYTES] {
        let Some((account, _)) = self.bytes.split_first_chunk::<{ ss58::ACCOUNT_ID_BYTES }>()
        else {
            unreachable!("a Falcon-512 header begins with a 32-byte account id")
        };
        account
    }

    /// Returns the parsed Falcon-512 mode (`Rotating` or `Fixed`).
    #[must_use]
    pub const fn mode(self) -> Falcon512Mode {
        self.mode
    }

    // laws: unverified -- reads little-endian generation field via split_at_checked
    /// Returns the little-endian signing generation.
    #[must_use]
    pub fn generation(self) -> u64 {
        read_generation(self.bytes)
    }

    // laws: unverified -- borrows fixed public-key chunk via split_at_checked
    /// Borrows the 897-byte Falcon-512 public key.
    #[must_use]
    pub fn public_key(self) -> &'bytes [u8; PUBLIC_KEY_BYTES_512] {
        let Some((_, rest)) = self.bytes.split_at_checked(pq_descriptor::HEADER_PREFIX_BYTES)
        else {
            unreachable!("offset 42 lies within a 1,003-byte Falcon-512 header")
        };
        let Some((public_key, _)) = rest.split_first_chunk::<PUBLIC_KEY_BYTES_512>() else {
            unreachable!("Falcon-512 public key is 897 bytes at offset 42")
        };
        public_key
    }

    // laws: unverified -- borrows fixed next-commitment chunk via split_at_checked
    /// Borrows the 64-byte next commitment.
    #[must_use]
    pub fn next_commitment(self) -> &'bytes [u8; COMMITMENT_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(NEXT_COMMITMENT_OFFSET_512) else {
            unreachable!("offset 939 lies within a 1,003-byte Falcon-512 header")
        };
        let Some((next, _)) = rest.split_first_chunk::<COMMITMENT_BYTES>() else {
            unreachable!("next commitment is 64 bytes at offset 939")
        };
        next
    }

    // laws: unverified -- checks stateless off-curve invariants via foreign SHAKE256 and curve25519
    /// Returns whether this header satisfies all stateless fixed-profile (`7`) authority
    /// invariants, including `rejects_legacy_public_keys`.
    #[must_use]
    pub fn is_valid_stateless(self) -> bool {
        if self.mode != Falcon512Mode::Fixed || self.generation() != 0 {
            return false;
        }
        let current = commitment_512_bytes(Falcon512Mode::Fixed, self.public_key());
        if *self.next_commitment() != current {
            return false;
        }
        let Ok(descriptor) = PqDescriptor::try_new(PqProfile::Falcon512Fixed, &current) else {
            return false;
        };
        *self.account() == descriptor.account_id()
    }

    /// Parses a fixed-width 1,003-byte array as a Falcon-512 header.
    fn parse_array(array: &'bytes [u8; HEADER_BYTES_512]) -> Result<Self, ParseError> {
        let Some(&version) = array.get(ss58::ACCOUNT_ID_BYTES) else {
            return Err(ParseError::InvalidLength);
        };
        if version != VERSION {
            return Err(ParseError::UnsupportedVersion);
        }
        let Some(&algorithm) = array.get(ss58::ACCOUNT_ID_BYTES + 1) else {
            return Err(ParseError::InvalidLength);
        };
        let Some(mode) = Falcon512Mode::parse(algorithm) else {
            return Err(ParseError::UnsupportedProfile);
        };
        Ok(Self { bytes: array, mode })
    }
}

/// Zero-copy borrowed view over an encoded 1,669-byte Falcon-512 `SignerAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignerAddress512Ref<'bytes> {
    /// Raw 1,669-byte wire `MultiAddress::Raw` payload.
    bytes: &'bytes [u8; SIGNER_ADDRESS_BYTES_512],
    /// Parsed Falcon-512 mode (`6` or `7`).
    mode: Falcon512Mode,
}

impl<'bytes> SignerAddress512Ref<'bytes> {
    // laws: unverified -- splits fixed 1,669-byte wire payload via split_first_chunk
    /// Parses a 1,669-byte `MultiAddress::Raw` payload as a Falcon-512 `SignerAddress`.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<SIGNER_ADDRESS_BYTES_512>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        let Some((header_bytes, _)) = array.split_first_chunk::<HEADER_BYTES_512>() else {
            return Err(ParseError::InvalidLength);
        };
        let header = Header512Ref::parse_array(header_bytes)?;
        Ok(Self { bytes: array, mode: header.mode })
    }

    /// Borrows the complete 1,669-byte wire `SignerAddress`.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; SIGNER_ADDRESS_BYTES_512] {
        self.bytes
    }

    // laws: unverified -- borrows fixed leading header chunk via split_first_chunk
    /// Borrows the leading 1,003-byte [`Header512Ref`].
    #[must_use]
    pub fn header(self) -> Header512Ref<'bytes> {
        let Some((header_bytes, _)) = self.bytes.split_first_chunk::<HEADER_BYTES_512>() else {
            unreachable!("a 1,669-byte Falcon-512 signer address begins with a 1,003-byte header")
        };
        Header512Ref { bytes: header_bytes, mode: self.mode }
    }

    // laws: unverified -- borrows fixed trailing signature chunk via split_at_checked
    /// Borrows the trailing 666-byte padded Falcon-512 signature.
    #[must_use]
    pub fn signature(self) -> &'bytes [u8; SIGNATURE_BYTES_512] {
        let Some((_, rest)) = self.bytes.split_at_checked(HEADER_BYTES_512) else {
            unreachable!("offset 1,003 lies within a 1,669-byte Falcon-512 signer address")
        };
        let Some((signature, _)) = rest.split_first_chunk::<SIGNATURE_BYTES_512>() else {
            unreachable!("Falcon-512 signature is 666 bytes at offset 1,003")
        };
        signature
    }
}

/// Zero-copy borrowed view over an encoded 1,899-byte Falcon-1024 header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Header1024Ref<'bytes> {
    /// Raw 1,899-byte wire header.
    bytes: &'bytes [u8; HEADER_BYTES_1024],
    /// Parsed Falcon-1024 mode (`8` or `9`).
    mode: Falcon1024Mode,
}

impl<'bytes> Header1024Ref<'bytes> {
    // laws: unverified -- splits fixed 1,899-byte wire header via split_first_chunk
    /// Parses a 1,899-byte Falcon-1024 header without allocating.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<HEADER_BYTES_1024>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        Self::parse_array(array)
    }

    /// Borrows the complete 1,899-byte wire header.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; HEADER_BYTES_1024] {
        self.bytes
    }

    // laws: unverified -- borrows fixed leading account chunk via split_first_chunk
    /// Borrows the 32-byte permanent account identifier.
    #[must_use]
    pub fn account(self) -> &'bytes [u8; ss58::ACCOUNT_ID_BYTES] {
        let Some((account, _)) = self.bytes.split_first_chunk::<{ ss58::ACCOUNT_ID_BYTES }>()
        else {
            unreachable!("a Falcon-1024 header begins with a 32-byte account id")
        };
        account
    }

    /// Returns the parsed Falcon-1024 mode (`Rotating` or `Fixed`).
    #[must_use]
    pub const fn mode(self) -> Falcon1024Mode {
        self.mode
    }

    // laws: unverified -- reads little-endian generation field via split_at_checked
    /// Returns the little-endian signing generation.
    #[must_use]
    pub fn generation(self) -> u64 {
        read_generation(self.bytes)
    }

    // laws: unverified -- borrows fixed public-key chunk via split_at_checked
    /// Borrows the 1,793-byte Falcon-1024 public key.
    #[must_use]
    pub fn public_key(self) -> &'bytes [u8; PUBLIC_KEY_BYTES_1024] {
        let Some((_, rest)) = self.bytes.split_at_checked(pq_descriptor::HEADER_PREFIX_BYTES)
        else {
            unreachable!("offset 42 lies within a 1,899-byte Falcon-1024 header")
        };
        let Some((public_key, _)) = rest.split_first_chunk::<PUBLIC_KEY_BYTES_1024>() else {
            unreachable!("Falcon-1024 public key is 1,793 bytes at offset 42")
        };
        public_key
    }

    // laws: unverified -- borrows fixed next-commitment chunk via split_at_checked
    /// Borrows the 64-byte next commitment.
    #[must_use]
    pub fn next_commitment(self) -> &'bytes [u8; COMMITMENT_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(NEXT_COMMITMENT_OFFSET_1024) else {
            unreachable!("offset 1,835 lies within a 1,899-byte Falcon-1024 header")
        };
        let Some((next, _)) = rest.split_first_chunk::<COMMITMENT_BYTES>() else {
            unreachable!("next commitment is 64 bytes at offset 1,835")
        };
        next
    }

    // laws: unverified -- checks stateless off-curve invariants via foreign SHAKE256 and curve25519
    /// Returns whether this header satisfies all stateless fixed-profile (`9`) authority
    /// invariants, including `rejects_legacy_public_keys`.
    #[must_use]
    pub fn is_valid_stateless(self) -> bool {
        if self.mode != Falcon1024Mode::Fixed || self.generation() != 0 {
            return false;
        }
        let current = commitment_1024_bytes(Falcon1024Mode::Fixed, self.public_key());
        if *self.next_commitment() != current {
            return false;
        }
        let Ok(descriptor) = PqDescriptor::try_new(PqProfile::Falcon1024Fixed, &current) else {
            return false;
        };
        *self.account() == descriptor.account_id()
    }

    /// Parses a fixed-width 1,899-byte array as a Falcon-1024 header.
    fn parse_array(array: &'bytes [u8; HEADER_BYTES_1024]) -> Result<Self, ParseError> {
        let Some(&version) = array.get(ss58::ACCOUNT_ID_BYTES) else {
            return Err(ParseError::InvalidLength);
        };
        if version != VERSION {
            return Err(ParseError::UnsupportedVersion);
        }
        let Some(&algorithm) = array.get(ss58::ACCOUNT_ID_BYTES + 1) else {
            return Err(ParseError::InvalidLength);
        };
        let Some(mode) = Falcon1024Mode::parse(algorithm) else {
            return Err(ParseError::UnsupportedProfile);
        };
        Ok(Self { bytes: array, mode })
    }
}

/// Zero-copy borrowed view over an encoded 3,179-byte Falcon-1024 `SignerAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignerAddress1024Ref<'bytes> {
    /// Raw 3,179-byte wire `MultiAddress::Raw` payload.
    bytes: &'bytes [u8; SIGNER_ADDRESS_BYTES_1024],
    /// Parsed Falcon-1024 mode (`8` or `9`).
    mode: Falcon1024Mode,
}

impl<'bytes> SignerAddress1024Ref<'bytes> {
    // laws: unverified -- splits fixed 3,179-byte wire payload via split_first_chunk
    /// Parses a 3,179-byte `MultiAddress::Raw` payload as a Falcon-1024 `SignerAddress`.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, ParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<SIGNER_ADDRESS_BYTES_1024>() else {
            return Err(ParseError::InvalidLength);
        };
        if !trailing.is_empty() {
            return Err(ParseError::InvalidLength);
        }
        let Some((header_bytes, _)) = array.split_first_chunk::<HEADER_BYTES_1024>() else {
            return Err(ParseError::InvalidLength);
        };
        let header = Header1024Ref::parse_array(header_bytes)?;
        Ok(Self { bytes: array, mode: header.mode })
    }

    /// Borrows the complete 3,179-byte wire `SignerAddress`.
    #[must_use]
    pub const fn as_bytes(self) -> &'bytes [u8; SIGNER_ADDRESS_BYTES_1024] {
        self.bytes
    }

    // laws: unverified -- borrows fixed leading header chunk via split_first_chunk
    /// Borrows the leading 1,899-byte [`Header1024Ref`].
    #[must_use]
    pub fn header(self) -> Header1024Ref<'bytes> {
        let Some((header_bytes, _)) = self.bytes.split_first_chunk::<HEADER_BYTES_1024>() else {
            unreachable!("a 3,179-byte Falcon-1024 signer address begins with a 1,899-byte header")
        };
        Header1024Ref { bytes: header_bytes, mode: self.mode }
    }

    // laws: unverified -- borrows fixed trailing signature chunk via split_at_checked
    /// Borrows the trailing 1,280-byte padded Falcon-1024 signature.
    #[must_use]
    pub fn signature(self) -> &'bytes [u8; SIGNATURE_BYTES_1024] {
        let Some((_, rest)) = self.bytes.split_at_checked(HEADER_BYTES_1024) else {
            unreachable!("offset 1,899 lies within a 3,179-byte Falcon-1024 signer address")
        };
        let Some((signature, _)) = rest.split_first_chunk::<SIGNATURE_BYTES_1024>() else {
            unreachable!("Falcon-1024 signature is 1,280 bytes at offset 1,899")
        };
        signature
    }
}

/// Inputs for signing a Falcon-512 transaction proof.
#[derive(Debug, Clone, Copy)]
pub struct Sign512Request<'call> {
    /// Permanent 32-byte account identifier.
    pub account: &'call [u8; ss58::ACCOUNT_ID_BYTES],
    /// Selected Falcon-512 mode (`Rotating` or `Fixed`).
    pub mode: Falcon512Mode,
    /// Signing generation (`0` for `Fixed`, `< u64::MAX` for `Rotating`).
    pub generation: u64,
    /// Next 64-byte commitment.
    pub next_commitment: &'call [u8; COMMITMENT_BYTES],
    /// Complete unshortened signing payload (`<= 16 MiB`).
    pub payload: &'call Payload<'call>,
    /// Hedging randomness (`32` bytes).
    pub randomness: &'call [u8; RANDOMNESS_BYTES],
}

/// Inputs for signing a Falcon-1024 transaction proof.
#[derive(Debug, Clone, Copy)]
pub struct Sign1024Request<'call> {
    /// Permanent 32-byte account identifier.
    pub account: &'call [u8; ss58::ACCOUNT_ID_BYTES],
    /// Selected Falcon-1024 mode (`Rotating` or `Fixed`).
    pub mode: Falcon1024Mode,
    /// Signing generation (`0` for `Fixed`, `< u64::MAX` for `Rotating`).
    pub generation: u64,
    /// Next 64-byte commitment.
    pub next_commitment: &'call [u8; COMMITMENT_BYTES],
    /// Complete unshortened signing payload (`<= 16 MiB`).
    pub payload: &'call Payload<'call>,
    /// Hedging randomness (`32` bytes).
    pub randomness: &'call [u8; RANDOMNESS_BYTES],
}

/// Inputs for signing a detached Falcon message (`<= 16 MiB` message, `<= 255 B` context).
#[derive(Debug, Clone, Copy)]
pub struct DetachedMessage<'call> {
    /// Domain context string (at most `255` bytes).
    pub context: &'call [u8],
    /// Message bytes (at most `16 MiB`).
    pub message: &'call [u8],
    /// Hedging randomness (`32` bytes).
    pub randomness: &'call [u8; RANDOMNESS_BYTES],
}

/// Reasons Falcon key or account derivation fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeriveError {
    /// Derived commitment produced an invalid descriptor.
    InvalidDescriptor(PqDescriptorError),
    /// Falcon NTRU key generation exhausted its attempt limit.
    Keygen(KeygenError),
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

impl From<KeygenError> for DeriveError {
    // laws: unverified -- wraps foreign bittensor_crypto Falcon keygen error type
    fn from(source: KeygenError) -> Self {
        Self::Keygen(source)
    }
}

impl fmt::Display for DeriveError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidDescriptor(_) => {
                "derived Falcon commitment produced an invalid descriptor"
            }
            Self::Keygen(_) => "Falcon key generation failed",
            Self::SearchExhausted => "fixed Falcon off-curve account search was exhausted",
            Self::UnsupportedRole => "Falcon HKDF role byte is not supported",
        })
    }
}

impl Error for DeriveError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidDescriptor(source) => Some(source),
            Self::Keygen(source) => Some(source),
            Self::SearchExhausted | Self::UnsupportedRole => None,
        }
    }
}

/// Reasons Falcon signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// A detached message context exceeds [`MAX_CONTEXT_BYTES`] (`255`).
    ContextTooLong,
    /// Signing generation reached `u64::MAX` and cannot rotate further.
    GenerationExhausted,
    /// The supplied next commitment violates rotating policy (zero or unchanged).
    InvalidNextCommitment,
    /// Fixed-profile authority invariants (account, generation, off-curve, commitment) failed.
    InvalidStatelessAuthority,
    /// Falcon NTRU key generation failed during seed-based signing.
    Keygen(KeygenError),
    /// The unshortened signing payload or detached message exceeds `16 MiB`.
    PayloadTooLarge,
    /// The underlying original-Falcon signing primitive failed.
    Sign(bittensor_crypto::falcon::SignError),
}

impl From<KeygenError> for SignError {
    // laws: unverified -- wraps foreign bittensor_crypto Falcon keygen error type
    fn from(source: KeygenError) -> Self {
        Self::Keygen(source)
    }
}

impl From<bittensor_crypto::falcon::SignError> for SignError {
    // laws: unverified -- wraps foreign bittensor_crypto Falcon signing error type
    fn from(source: bittensor_crypto::falcon::SignError) -> Self {
        Self::Sign(source)
    }
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::ContextTooLong => "Falcon detached message context exceeds 255 bytes",
            Self::GenerationExhausted => "Falcon signing generation reached u64::MAX",
            Self::InvalidNextCommitment => "Falcon next commitment violates rotating policy",
            Self::InvalidStatelessAuthority => "Falcon fixed-profile authority invariants failed",
            Self::Keygen(_) => "Falcon key generation failed during signing",
            Self::PayloadTooLarge => "Falcon signing payload or message exceeds 16 MiB",
            Self::Sign(_) => "Falcon signing primitive failed",
        })
    }
}

impl Error for SignError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Keygen(source) => Some(source),
            Self::Sign(source) => Some(source),
            Self::ContextTooLong
            | Self::GenerationExhausted
            | Self::InvalidNextCommitment
            | Self::InvalidStatelessAuthority
            | Self::PayloadTooLarge => None,
        }
    }
}

/// Reasons Falcon authorization verification fails.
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
    /// The Falcon signature or public key fails original-Falcon verification.
    InvalidSignature(bittensor_crypto::falcon::VerifyError),
    /// Fixed-profile stateless authority invariants (including off-curve check) failed.
    InvalidStatelessAuthority,
    /// The unshortened signing payload overflows or exceeds `16 MiB`.
    PayloadTooLarge,
    /// The proof profile does not match `authority.descriptor.profile()`.
    ProfileMismatch,
    /// The supplied `PqAuthority` descriptor does not match this Falcon parameter set.
    UnsupportedDescriptorProfile,
}

impl From<bittensor_crypto::falcon::VerifyError> for VerifyError {
    // laws: unverified -- wraps foreign bittensor_crypto Falcon verification error type
    fn from(source: bittensor_crypto::falcon::VerifyError) -> Self {
        Self::InvalidSignature(source)
    }
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::AccountMismatch => "Falcon proof account disagrees with authority",
            Self::CommitmentMismatch => "Falcon public key commitment disagrees with authority",
            Self::GenerationExhausted => "Falcon authority generation reached u64::MAX",
            Self::GenerationMismatch => "Falcon proof generation disagrees with authority",
            Self::InvalidNextCommitment => "Falcon next commitment violates rotation policy",
            Self::InvalidSignature(_) => "Falcon signature or public key failed verification",
            Self::InvalidStatelessAuthority => "Falcon fixed-profile authority invariants failed",
            Self::PayloadTooLarge => "Falcon signing payload exceeds 16 MiB",
            Self::ProfileMismatch => "Falcon proof profile disagrees with authority",
            Self::UnsupportedDescriptorProfile => {
                "authority descriptor does not match Falcon parameter set"
            }
        })
    }
}

impl Error for VerifyError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidSignature(source) => Some(source),
            Self::AccountMismatch
            | Self::CommitmentMismatch
            | Self::GenerationExhausted
            | Self::GenerationMismatch
            | Self::InvalidNextCommitment
            | Self::InvalidStatelessAuthority
            | Self::PayloadTooLarge
            | Self::ProfileMismatch
            | Self::UnsupportedDescriptorProfile => None,
        }
    }
}

/// Zeroize-on-drop buffer for the 125-byte Falcon signing stream input.
#[clippy::has_significant_drop]
struct SigningStreamInput {
    /// `SIGNING_DOMAIN(27) || [2, profile](2) || randomness(32) || binding(64)`.
    bytes: [u8; SIGNING_STREAM_INPUT_BYTES],
}

impl SigningStreamInput {
    /// Builds `SIGNING_DOMAIN || [2, profile] || randomness || SHAKE256_64(seed || digest || pk)`.
    fn build(
        profile: u8,
        seed: &DerivedSeed,
        digest: &[u8; DIGEST_BYTES],
        public_key: &[u8],
        randomness: &[u8; RANDOMNESS_BYTES],
    ) -> Self {
        let mut binding = SecretBinding { bytes: [0_u8; DIGEST_BYTES] };
        let mut xof = Shake256::EMPTY;
        xof.update(seed.expose_secret());
        xof.update(digest);
        xof.update(public_key);
        let mut reader = Zeroizing::new(xof.reader());
        reader.squeeze(&mut binding.bytes);

        let mut input = Self { bytes: [0_u8; SIGNING_STREAM_INPUT_BYTES] };
        if let Some((domain_slot, rest)) = input.bytes.split_first_chunk_mut::<27>()
            && let Some((tag_slot, rest)) = rest.split_first_chunk_mut::<2>()
            && let Some((rnd_slot, bind_slot)) = rest.split_first_chunk_mut::<RANDOMNESS_BYTES>()
        {
            pq_descriptor::copy_bytes(domain_slot, SIGNING_DOMAIN);
            *tag_slot = [VERSION, profile];
            *rnd_slot = *randomness;
            pq_descriptor::copy_bytes(bind_slot, &binding.bytes);
        }
        input
    }
}

impl Zeroize for SigningStreamInput {
    // laws: unverified -- wipes signing stream input through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for SigningStreamInput {
    // laws: unverified -- wipes signing stream input on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SigningStreamInput {}

impl fmt::Debug for SigningStreamInput {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SigningStreamInput(<redacted>)")
    }
}

/// Zeroize-on-drop buffer for the 64-byte Falcon signing binding digest.
#[clippy::has_significant_drop]
struct SecretBinding {
    /// `SHAKE256_64(seed || digest || public_key)`.
    bytes: [u8; DIGEST_BYTES],
}

impl Zeroize for SecretBinding {
    // laws: unverified -- wipes signing binding digest through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for SecretBinding {
    // laws: unverified -- wipes signing binding digest on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecretBinding {}

// laws: unverified -- hashes Falcon-512 public key via foreign bittensor_crypto SHAKE256
/// Writes the 64-byte Falcon-512 commitment binding the exact `mode` (`6` or `7`) into `output`.
pub fn commitment_512(
    mode: Falcon512Mode,
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
    output: &mut [u8; COMMITMENT_BYTES],
) {
    commitment_raw(mode.as_byte(), public_key, output);
}

// laws: unverified -- hashes Falcon-512 public key via foreign bittensor_crypto SHAKE256
/// Computes and returns the 64-byte Falcon-512 commitment binding `mode`.
#[must_use]
pub fn commitment_512_bytes(
    mode: Falcon512Mode,
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
) -> [u8; COMMITMENT_BYTES] {
    let mut digest = [0_u8; COMMITMENT_BYTES];
    commitment_512(mode, public_key, &mut digest);
    digest
}

// laws: unverified -- hashes Falcon-1024 public key via foreign bittensor_crypto SHAKE256
/// Writes the 64-byte Falcon-1024 commitment binding the exact `mode` (`8` or `9`) into `output`.
pub fn commitment_1024(
    mode: Falcon1024Mode,
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
    output: &mut [u8; COMMITMENT_BYTES],
) {
    commitment_raw(mode.as_byte(), public_key, output);
}

// laws: unverified -- hashes Falcon-1024 public key via foreign bittensor_crypto SHAKE256
/// Computes and returns the 64-byte Falcon-1024 commitment binding `mode`.
#[must_use]
pub fn commitment_1024_bytes(
    mode: Falcon1024Mode,
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
) -> [u8; COMMITMENT_BYTES] {
    let mut digest = [0_u8; COMMITMENT_BYTES];
    commitment_1024(mode, public_key, &mut digest);
    digest
}

// laws: unverified -- streams foreign bittensor_runtime Payload through foreign SHAKE256
/// Streams a Falcon-512 `header` and unshortened `payload` (`<= 16 MiB`) into its 64-byte
/// transaction digest.
pub fn compute_512_digest(
    header: Header512Ref<'_>,
    payload: &Payload<'_>,
    output: &mut [u8; DIGEST_BYTES],
) -> Result<(), FeedError> {
    compute_tx_digest(
        header.mode().as_byte(),
        header.public_key(),
        header.as_bytes(),
        payload,
        output,
    )
}

// laws: unverified -- streams foreign bittensor_runtime Payload through foreign SHAKE256
/// Streams a Falcon-1024 `header` and unshortened `payload` (`<= 16 MiB`) into its 64-byte
/// transaction digest.
pub fn compute_1024_digest(
    header: Header1024Ref<'_>,
    payload: &Payload<'_>,
    output: &mut [u8; DIGEST_BYTES],
) -> Result<(), FeedError> {
    compute_tx_digest(
        header.mode().as_byte(),
        header.public_key(),
        header.as_bytes(),
        payload,
        output,
    )
}

// laws: unverified -- derives Falcon seed via foreign bittensor_crypto HKDF-SHA-512
/// Derives the 32-byte Falcon seed for `(profile, role, index)` via RFC 5869 `HKDF-SHA-512`
/// into `output`.
pub fn derive_seed(
    master: &MasterSeed,
    profile: FalconProfile,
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

// laws: unverified -- generates foreign bittensor_crypto Falcon-512 keypair from seed
/// Expands a derived 32-byte seed into a deterministic Falcon-512 keypair via the pinned
/// `bittensor/falcon/v1/keygen` SHAKE256 recovery stream.
pub fn keygen_512_from_derived_seed(
    mode: Falcon512Mode,
    seed: &DerivedSeed,
    scratch: &mut KeygenScratch512,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_512],
    output_secret: &mut SecretKey512,
) -> Result<(), DeriveError> {
    let mut kgen_seed = DerivedSeed::ZERO;
    expand_keygen_seed(mode.as_byte(), seed, &mut kgen_seed);
    bittensor_crypto::falcon::keygen_512_from_seed(
        kgen_seed.expose_secret(),
        scratch,
        output_public,
        output_secret,
    )
    .map_err(DeriveError::Keygen)
}

// laws: unverified -- generates foreign bittensor_crypto Falcon-1024 keypair from seed
/// Expands a derived 32-byte seed into a deterministic Falcon-1024 keypair via the pinned
/// `bittensor/falcon/v1/keygen` SHAKE256 recovery stream.
pub fn keygen_1024_from_derived_seed(
    mode: Falcon1024Mode,
    seed: &DerivedSeed,
    scratch: &mut KeygenScratch1024,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_1024],
    output_secret: &mut SecretKey1024,
) -> Result<(), DeriveError> {
    let mut kgen_seed = DerivedSeed::ZERO;
    expand_keygen_seed(mode.as_byte(), seed, &mut kgen_seed);
    bittensor_crypto::falcon::keygen_1024_from_seed(
        kgen_seed.expose_secret(),
        scratch,
        output_public,
        output_secret,
    )
    .map_err(DeriveError::Keygen)
}

// laws: unverified -- derives foreign bittensor_crypto Falcon-512 keypair from master seed
/// Derives the Falcon-512 keypair for `(mode, index)` from `master`.
pub fn derive_512_keypair(
    master: &MasterSeed,
    mode: Falcon512Mode,
    index: u64,
    scratch: &mut KeygenScratch512,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_512],
    output_secret: &mut SecretKey512,
) -> Result<(), DeriveError> {
    let mut seed = DerivedSeed::ZERO;
    derive_transaction_seed(master, mode.to_falcon_profile(), index, &mut seed);
    keygen_512_from_derived_seed(mode, &seed, scratch, output_public, output_secret)
}

// laws: unverified -- derives foreign bittensor_crypto Falcon-1024 keypair from master seed
/// Derives the Falcon-1024 keypair for `(mode, index)` from `master`.
pub fn derive_1024_keypair(
    master: &MasterSeed,
    mode: Falcon1024Mode,
    index: u64,
    scratch: &mut KeygenScratch1024,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_1024],
    output_secret: &mut SecretKey1024,
) -> Result<(), DeriveError> {
    let mut seed = DerivedSeed::ZERO;
    derive_transaction_seed(master, mode.to_falcon_profile(), index, &mut seed);
    keygen_1024_from_derived_seed(mode, &seed, scratch, output_public, output_secret)
}

// laws: unverified -- derives foreign Falcon-512 keypair and SHAKE256 descriptor commitment
/// Derives the rotating Falcon-512 (`profile = 6`) generation-0 keypair and permanent descriptor.
pub fn derive_512_rotating_descriptor(
    master: &MasterSeed,
    scratch: &mut KeygenScratch512,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_512],
    output_secret: &mut SecretKey512,
) -> Result<PqDescriptor, DeriveError> {
    derive_512_keypair(master, Falcon512Mode::Rotating, 0, scratch, output_public, output_secret)?;
    let initial = commitment_512_bytes(Falcon512Mode::Rotating, output_public);
    PqDescriptor::try_new(PqProfile::Falcon512Rotating, &initial)
        .map_err(DeriveError::InvalidDescriptor)
}

// laws: unverified -- derives foreign Falcon-1024 keypair and SHAKE256 descriptor commitment
/// Derives the rotating Falcon-1024 (`profile = 8`) generation-0 keypair and permanent descriptor.
pub fn derive_1024_rotating_descriptor(
    master: &MasterSeed,
    scratch: &mut KeygenScratch1024,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_1024],
    output_secret: &mut SecretKey1024,
) -> Result<PqDescriptor, DeriveError> {
    derive_1024_keypair(
        master,
        Falcon1024Mode::Rotating,
        0,
        scratch,
        output_public,
        output_secret,
    )?;
    let initial = commitment_1024_bytes(Falcon1024Mode::Rotating, output_public);
    PqDescriptor::try_new(PqProfile::Falcon1024Rotating, &initial)
        .map_err(DeriveError::InvalidDescriptor)
}

// laws: unverified -- scans foreign Falcon-512 keypairs for an off-curve fixed account
/// Derives the fixed Falcon-512 (`profile = 7`) account by scanning `0..256` for the first
/// off-curve account.
pub fn derive_512_fixed_account(
    master: &MasterSeed,
    scratch: &mut KeygenScratch512,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_512],
    output_secret: &mut SecretKey512,
) -> Result<FixedAccount, DeriveError> {
    derive_512_fixed_account_within(
        master,
        authorization::MAX_STATELESS_KEY_ATTEMPTS,
        scratch,
        output_public,
        output_secret,
    )
}

// laws: unverified -- scans foreign Falcon-512 keypairs in bounded loop for off-curve account
/// Derives the fixed Falcon-512 (`profile = 7`) account within `0..limit.min(256)` indices.
pub fn derive_512_fixed_account_within(
    master: &MasterSeed,
    limit: u64,
    scratch: &mut KeygenScratch512,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_512],
    output_secret: &mut SecretKey512,
) -> Result<FixedAccount, DeriveError> {
    let bounded = limit.min(authorization::MAX_STATELESS_KEY_ATTEMPTS);
    for index in 0..bounded {
        derive_512_keypair(
            master,
            Falcon512Mode::Fixed,
            index,
            scratch,
            output_public,
            output_secret,
        )?;
        let initial = commitment_512_bytes(Falcon512Mode::Fixed, output_public);
        if let Ok(descriptor) = PqDescriptor::try_new(PqProfile::Falcon512Fixed, &initial) {
            return Ok(FixedAccount { descriptor, transaction_index: index });
        }
    }
    wipe::bytes(output_public);
    *output_secret = SecretKey512::ZERO;
    Err(DeriveError::SearchExhausted)
}

// laws: unverified -- scans foreign Falcon-1024 keypairs for an off-curve fixed account
/// Derives the fixed Falcon-1024 (`profile = 9`) account by scanning `0..256` for the first
/// off-curve account.
pub fn derive_1024_fixed_account(
    master: &MasterSeed,
    scratch: &mut KeygenScratch1024,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_1024],
    output_secret: &mut SecretKey1024,
) -> Result<FixedAccount, DeriveError> {
    derive_1024_fixed_account_within(
        master,
        authorization::MAX_STATELESS_KEY_ATTEMPTS,
        scratch,
        output_public,
        output_secret,
    )
}

// laws: unverified -- scans foreign Falcon-1024 keypairs in bounded loop for off-curve account
/// Derives the fixed Falcon-1024 (`profile = 9`) account within `0..limit.min(256)` indices.
pub fn derive_1024_fixed_account_within(
    master: &MasterSeed,
    limit: u64,
    scratch: &mut KeygenScratch1024,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_1024],
    output_secret: &mut SecretKey1024,
) -> Result<FixedAccount, DeriveError> {
    let bounded = limit.min(authorization::MAX_STATELESS_KEY_ATTEMPTS);
    for index in 0..bounded {
        derive_1024_keypair(
            master,
            Falcon1024Mode::Fixed,
            index,
            scratch,
            output_public,
            output_secret,
        )?;
        let initial = commitment_1024_bytes(Falcon1024Mode::Fixed, output_public);
        if let Ok(descriptor) = PqDescriptor::try_new(PqProfile::Falcon1024Fixed, &initial) {
            return Ok(FixedAccount { descriptor, transaction_index: index });
        }
    }
    wipe::bytes(output_public);
    *output_secret = SecretKey1024::ZERO;
    Err(DeriveError::SearchExhausted)
}

// laws: unverified -- derives foreign Falcon-512 keypair and signs foreign Payload
/// Signs a Falcon-512 transaction proof from a derived `seed`, writing the 1,669-byte
/// `SignerAddress` into `output`.
pub fn sign_512_from_seed(
    seed: &DerivedSeed,
    request: &Sign512Request<'_>,
    keygen_scratch: &mut KeygenScratch512,
    sign_scratch: &mut SignScratch512,
    output: &mut [u8; SIGNER_ADDRESS_BYTES_512],
) -> Result<(), SignError> {
    if request.generation == u64::MAX {
        return Err(SignError::GenerationExhausted);
    }
    if request.payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    let mut public_key = [0_u8; PUBLIC_KEY_BYTES_512];
    let mut secret_key = SecretKey512::ZERO;
    keygen_512_from_derived_seed(
        request.mode,
        seed,
        keygen_scratch,
        &mut public_key,
        &mut secret_key,
    )
    .map_err(|failure| match failure {
        DeriveError::Keygen(keygen_err) => SignError::Keygen(keygen_err),
        DeriveError::InvalidDescriptor(_)
        | DeriveError::SearchExhausted
        | DeriveError::UnsupportedRole => SignError::InvalidStatelessAuthority,
    })?;
    sign_512_with_key(seed, &secret_key, &public_key, request, sign_scratch, output)
}

// laws: unverified -- signs transaction proof with foreign bittensor_crypto Falcon-512 key
/// Signs a Falcon-512 transaction proof using a pre-derived `secret_key`, `public_key`, and
/// `seed` (used for the Subtensor signing binding digest), writing 1,669 bytes into `output`.
pub fn sign_512_with_key(
    seed: &DerivedSeed,
    secret_key: &SecretKey512,
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
    request: &Sign512Request<'_>,
    sign_scratch: &mut SignScratch512,
    output: &mut [u8; SIGNER_ADDRESS_BYTES_512],
) -> Result<(), SignError> {
    let current = commitment_512_bytes(request.mode, public_key);
    let _: [u8; COMMITMENT_BYTES] = validate_sign_policy(
        request.mode.to_pq_profile(),
        request.account,
        request.generation,
        &current,
        request.next_commitment,
    )?;
    if request.payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    write_header_512(public_key, request, output);
    let mut digest = [0_u8; DIGEST_BYTES];
    let digest_ok = {
        let Some((header_bytes, _)) = output.split_first_chunk::<HEADER_BYTES_512>() else {
            wipe::bytes(output);
            return Err(SignError::PayloadTooLarge);
        };
        let header = Header512Ref { bytes: header_bytes, mode: request.mode };
        compute_512_digest(header, request.payload, &mut digest)
    };
    if digest_ok.is_err() {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    }
    let stream_input = SigningStreamInput::build(
        request.mode.as_byte(),
        seed,
        &digest,
        public_key,
        request.randomness,
    );
    let Some((_, sig_tail)) = output.split_at_mut_checked(HEADER_BYTES_512) else {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    };
    let Some((sig_slot, _)) = sig_tail.split_first_chunk_mut::<SIGNATURE_BYTES_512>() else {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    };
    if let Err(failure) = bittensor_crypto::falcon::sign_512_original(
        secret_key,
        &digest,
        &stream_input.bytes,
        sign_scratch,
        sig_slot,
    ) {
        wipe::bytes(output);
        return Err(SignError::Sign(failure));
    }
    Ok(())
}

// laws: unverified -- derives foreign Falcon-1024 keypair and signs foreign Payload
/// Signs a Falcon-1024 transaction proof from a derived `seed`, writing the 3,179-byte
/// `SignerAddress` into `output`.
pub fn sign_1024_from_seed(
    seed: &DerivedSeed,
    request: &Sign1024Request<'_>,
    keygen_scratch: &mut KeygenScratch1024,
    sign_scratch: &mut SignScratch1024,
    output: &mut [u8; SIGNER_ADDRESS_BYTES_1024],
) -> Result<(), SignError> {
    if request.generation == u64::MAX {
        return Err(SignError::GenerationExhausted);
    }
    if request.payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    let mut public_key = [0_u8; PUBLIC_KEY_BYTES_1024];
    let mut secret_key = SecretKey1024::ZERO;
    keygen_1024_from_derived_seed(
        request.mode,
        seed,
        keygen_scratch,
        &mut public_key,
        &mut secret_key,
    )
    .map_err(|failure| match failure {
        DeriveError::Keygen(keygen_err) => SignError::Keygen(keygen_err),
        DeriveError::InvalidDescriptor(_)
        | DeriveError::SearchExhausted
        | DeriveError::UnsupportedRole => SignError::InvalidStatelessAuthority,
    })?;
    sign_1024_with_key(seed, &secret_key, &public_key, request, sign_scratch, output)
}

// laws: unverified -- signs transaction proof with foreign bittensor_crypto Falcon-1024 key
/// Signs a Falcon-1024 transaction proof using a pre-derived `secret_key`, `public_key`, and
/// `seed`, writing 3,179 bytes into `output`.
pub fn sign_1024_with_key(
    seed: &DerivedSeed,
    secret_key: &SecretKey1024,
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
    request: &Sign1024Request<'_>,
    sign_scratch: &mut SignScratch1024,
    output: &mut [u8; SIGNER_ADDRESS_BYTES_1024],
) -> Result<(), SignError> {
    let current = commitment_1024_bytes(request.mode, public_key);
    let _: [u8; COMMITMENT_BYTES] = validate_sign_policy(
        request.mode.to_pq_profile(),
        request.account,
        request.generation,
        &current,
        request.next_commitment,
    )?;
    if request.payload.unshortened_byte_len().is_none() {
        return Err(SignError::PayloadTooLarge);
    }
    write_header_1024(public_key, request, output);
    let mut digest = [0_u8; DIGEST_BYTES];
    let digest_ok = {
        let Some((header_bytes, _)) = output.split_first_chunk::<HEADER_BYTES_1024>() else {
            wipe::bytes(output);
            return Err(SignError::PayloadTooLarge);
        };
        let header = Header1024Ref { bytes: header_bytes, mode: request.mode };
        compute_1024_digest(header, request.payload, &mut digest)
    };
    if digest_ok.is_err() {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    }
    let stream_input = SigningStreamInput::build(
        request.mode.as_byte(),
        seed,
        &digest,
        public_key,
        request.randomness,
    );
    let Some((_, sig_tail)) = output.split_at_mut_checked(HEADER_BYTES_1024) else {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    };
    let Some((sig_slot, _)) = sig_tail.split_first_chunk_mut::<SIGNATURE_BYTES_1024>() else {
        wipe::bytes(output);
        return Err(SignError::PayloadTooLarge);
    };
    if let Err(failure) = bittensor_crypto::falcon::sign_1024_original(
        secret_key,
        &digest,
        &stream_input.bytes,
        sign_scratch,
        sig_slot,
    ) {
        wipe::bytes(output);
        return Err(SignError::Sign(failure));
    }
    Ok(())
}

// laws: unverified -- verifies Falcon-512 signature over foreign Payload via foreign crypto
/// Verifies a Falcon-512 `SignerAddress512Ref` over the complete unshortened `payload`.
pub fn verify_512_proof(
    proof: SignerAddress512Ref<'_>,
    payload: &Payload<'_>,
    scratch: &mut VerifyScratch512,
) -> Result<(), VerifyError> {
    let header = proof.header();
    if header.mode() == Falcon512Mode::Fixed && !header.is_valid_stateless() {
        return Err(VerifyError::InvalidStatelessAuthority);
    }
    verify_512_signature(header, proof.signature(), payload, scratch)
}

// laws: unverified -- verifies Falcon-512 proof against authority and foreign Payload
/// Verifies a Falcon-512 `SignerAddress512Ref` against independently trusted `authority`.
pub fn verify_512_authorization(
    proof: SignerAddress512Ref<'_>,
    payload: &Payload<'_>,
    authority: &PqAuthority,
    scratch: &mut VerifyScratch512,
) -> Result<(), VerifyError> {
    let descriptor = &authority.descriptor;
    if !matches!(descriptor.profile(), PqProfile::Falcon512Rotating | PqProfile::Falcon512Fixed) {
        return Err(VerifyError::UnsupportedDescriptorProfile);
    }
    let header = proof.header();
    let current = commitment_512_bytes(header.mode(), header.public_key());
    let _: [u8; COMMITMENT_BYTES] = validate_verify_authority(
        header.account(),
        header.mode().as_byte(),
        header.generation(),
        &current,
        header.next_commitment(),
        authority,
    )?;
    verify_512_signature(header, proof.signature(), payload, scratch)
}

// laws: unverified -- verifies Falcon-1024 signature over foreign Payload via foreign crypto
/// Verifies a Falcon-1024 `SignerAddress1024Ref` over the complete unshortened `payload`.
pub fn verify_1024_proof(
    proof: SignerAddress1024Ref<'_>,
    payload: &Payload<'_>,
    scratch: &mut VerifyScratch1024,
) -> Result<(), VerifyError> {
    let header = proof.header();
    if header.mode() == Falcon1024Mode::Fixed && !header.is_valid_stateless() {
        return Err(VerifyError::InvalidStatelessAuthority);
    }
    verify_1024_signature(header, proof.signature(), payload, scratch)
}

// laws: unverified -- verifies Falcon-1024 proof against authority and foreign Payload
/// Verifies a Falcon-1024 `SignerAddress1024Ref` against independently trusted `authority`.
pub fn verify_1024_authorization(
    proof: SignerAddress1024Ref<'_>,
    payload: &Payload<'_>,
    authority: &PqAuthority,
    scratch: &mut VerifyScratch1024,
) -> Result<(), VerifyError> {
    let descriptor = &authority.descriptor;
    if !matches!(descriptor.profile(), PqProfile::Falcon1024Rotating | PqProfile::Falcon1024Fixed) {
        return Err(VerifyError::UnsupportedDescriptorProfile);
    }
    let header = proof.header();
    let current = commitment_1024_bytes(header.mode(), header.public_key());
    let _: [u8; COMMITMENT_BYTES] = validate_verify_authority(
        header.account(),
        header.mode().as_byte(),
        header.generation(),
        &current,
        header.next_commitment(),
        authority,
    )?;
    verify_1024_signature(header, proof.signature(), payload, scratch)
}

/// Computes the Falcon-512 transaction digest and verifies `signature` against `header`.
fn verify_512_signature(
    header: Header512Ref<'_>,
    signature: &[u8; SIGNATURE_BYTES_512],
    payload: &Payload<'_>,
    scratch: &mut VerifyScratch512,
) -> Result<(), VerifyError> {
    let mut digest = [0_u8; DIGEST_BYTES];
    compute_512_digest(header, payload, &mut digest)
        .map_err(|FeedError::TooLarge| VerifyError::PayloadTooLarge)?;
    if header.public_key().first().copied() != Some(bittensor_crypto::falcon::PUBLIC_KEY_HEADER_512)
    {
        return Err(VerifyError::InvalidSignature(
            bittensor_crypto::falcon::VerifyError::InvalidPublicKey,
        ));
    }
    bittensor_crypto::falcon::verify_512_original(header.public_key(), &digest, signature, scratch)
        .map_err(VerifyError::InvalidSignature)
}

/// Computes the Falcon-1024 transaction digest and verifies `signature` against `header`.
fn verify_1024_signature(
    header: Header1024Ref<'_>,
    signature: &[u8; SIGNATURE_BYTES_1024],
    payload: &Payload<'_>,
    scratch: &mut VerifyScratch1024,
) -> Result<(), VerifyError> {
    let mut digest = [0_u8; DIGEST_BYTES];
    compute_1024_digest(header, payload, &mut digest)
        .map_err(|FeedError::TooLarge| VerifyError::PayloadTooLarge)?;
    if header.public_key().first().copied()
        != Some(bittensor_crypto::falcon::PUBLIC_KEY_HEADER_1024)
    {
        return Err(VerifyError::InvalidSignature(
            bittensor_crypto::falcon::VerifyError::InvalidPublicKey,
        ));
    }
    bittensor_crypto::falcon::verify_1024_original(header.public_key(), &digest, signature, scratch)
        .map_err(VerifyError::InvalidSignature)
}

// laws: unverified -- signs detached message with foreign bittensor_crypto Falcon-512 key
/// Signs a detached Falcon-512 message with `request.context` (`<= 255` bytes) and
/// `request.message` (`<= 16 MiB`), writing the 666-byte signature into `output`.
pub fn sign_512_message(
    mode: Falcon512Mode,
    seed: &DerivedSeed,
    secret_key: &SecretKey512,
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
    request: &DetachedMessage<'_>,
    scratch: &mut SignScratch512,
    output: &mut [u8; SIGNATURE_BYTES_512],
) -> Result<(), SignError> {
    let mut digest = [0_u8; DIGEST_BYTES];
    compute_detached_digest(
        mode.as_byte(),
        public_key,
        request.context,
        request.message,
        &mut digest,
    )?;
    let stream_input =
        SigningStreamInput::build(mode.as_byte(), seed, &digest, public_key, request.randomness);
    bittensor_crypto::falcon::sign_512_original(
        secret_key,
        &digest,
        &stream_input.bytes,
        scratch,
        output,
    )
    .map_err(SignError::Sign)
}

// laws: unverified -- signs detached message with foreign bittensor_crypto Falcon-1024 key
/// Signs a detached Falcon-1024 message with `request.context` (`<= 255` bytes) and
/// `request.message` (`<= 16 MiB`), writing the 1,280-byte signature into `output`.
pub fn sign_1024_message(
    mode: Falcon1024Mode,
    seed: &DerivedSeed,
    secret_key: &SecretKey1024,
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
    request: &DetachedMessage<'_>,
    scratch: &mut SignScratch1024,
    output: &mut [u8; SIGNATURE_BYTES_1024],
) -> Result<(), SignError> {
    let mut digest = [0_u8; DIGEST_BYTES];
    compute_detached_digest(
        mode.as_byte(),
        public_key,
        request.context,
        request.message,
        &mut digest,
    )?;
    let stream_input =
        SigningStreamInput::build(mode.as_byte(), seed, &digest, public_key, request.randomness);
    bittensor_crypto::falcon::sign_1024_original(
        secret_key,
        &digest,
        &stream_input.bytes,
        scratch,
        output,
    )
    .map_err(SignError::Sign)
}

// laws: unverified -- verifies detached message via foreign bittensor_crypto Falcon-512 verifier
/// Verifies a detached Falcon-512 message signature with `context` (`<= 255` bytes) and `message`
/// (`<= 16 MiB`).
#[must_use]
pub fn verify_512_message(
    mode: Falcon512Mode,
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
    message: &[u8],
    context: &[u8],
    signature: &[u8; SIGNATURE_BYTES_512],
    scratch: &mut VerifyScratch512,
) -> bool {
    if public_key.first().copied() != Some(bittensor_crypto::falcon::PUBLIC_KEY_HEADER_512) {
        return false;
    }
    let mut digest = [0_u8; DIGEST_BYTES];
    if compute_detached_digest(mode.as_byte(), public_key, context, message, &mut digest).is_err() {
        return false;
    }
    bittensor_crypto::falcon::verify_512_original(public_key, &digest, signature, scratch).is_ok()
}

// laws: unverified -- verifies detached message via foreign bittensor_crypto Falcon-1024 verifier
/// Verifies a detached Falcon-1024 message signature with `context` (`<= 255` bytes) and `message`
/// (`<= 16 MiB`).
#[must_use]
pub fn verify_1024_message(
    mode: Falcon1024Mode,
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
    message: &[u8],
    context: &[u8],
    signature: &[u8; SIGNATURE_BYTES_1024],
    scratch: &mut VerifyScratch1024,
) -> bool {
    if public_key.first().copied() != Some(bittensor_crypto::falcon::PUBLIC_KEY_HEADER_1024) {
        return false;
    }
    let mut digest = [0_u8; DIGEST_BYTES];
    if compute_detached_digest(mode.as_byte(), public_key, context, message, &mut digest).is_err() {
        return false;
    }
    bittensor_crypto::falcon::verify_1024_original(public_key, &digest, signature, scratch).is_ok()
}

/// Derives the 32-byte Falcon transaction seed (`role = 0`) without a panic path.
fn derive_transaction_seed(
    master: &MasterSeed,
    profile: FalconProfile,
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

/// Writes the 64-byte Falcon commitment `SHAKE256(KEY_DOMAIN || [2, profile] || public_key, 64)`.
fn commitment_raw(profile: u8, public_key: &[u8], output: &mut [u8; COMMITMENT_BYTES]) {
    let mut xof = Shake256::EMPTY;
    xof.update(KEY_DOMAIN);
    xof.update(&[VERSION, profile]);
    xof.update(public_key);
    let mut reader = xof.reader();
    reader.squeeze(output);
}

/// Expands `seed` into the 32-byte `fn-dsa-kgen` seed through `KEYGEN_DOMAIN || [2, profile]`.
fn expand_keygen_seed(profile: u8, seed: &DerivedSeed, output: &mut DerivedSeed) {
    let mut xof = Shake256::EMPTY;
    xof.update(KEYGEN_DOMAIN);
    xof.update(&[VERSION, profile]);
    xof.update(seed.expose_secret());
    let mut reader = Zeroizing::new(xof.reader());
    reader.squeeze(output.expose_secret_mut());
}

/// Computes the 64-byte Falcon transaction digest streaming `payload` (`<= 16 MiB`).
fn compute_tx_digest(
    profile: u8,
    public_key: &[u8],
    header_bytes: &[u8],
    payload: &Payload<'_>,
    output: &mut [u8; DIGEST_BYTES],
) -> Result<(), FeedError> {
    if payload.unshortened_byte_len().is_none() {
        return Err(FeedError::TooLarge);
    }
    let mut xof = Shake256::EMPTY;
    xof.update(MESSAGE_DOMAIN);
    xof.update(&[VERSION, profile]);
    xof.update(TRANSACTION_CONTEXT_SCALED);
    xof.update(public_key);
    xof.update(TRANSACTION_DOMAIN);
    xof.update(header_bytes);
    payload.feed(&mut |chunk| xof.update(chunk))?;
    let mut reader = xof.reader();
    reader.squeeze(output);
    Ok(())
}

/// Computes the 64-byte Falcon detached message digest with SCALE-encoded `context`.
fn compute_detached_digest(
    profile: u8,
    public_key: &[u8],
    context: &[u8],
    message: &[u8],
    output: &mut [u8; DIGEST_BYTES],
) -> Result<(), SignError> {
    let Ok(context_len) = u8::try_from(context.len()) else {
        return Err(SignError::ContextTooLong);
    };
    if message.len() > authorization::MAX_PAYLOAD_BYTES {
        return Err(SignError::PayloadTooLarge);
    }
    let mut prefix = [0_u8; compact::MAX_ENCODED_BYTES];
    let Ok(prefix_len) = compact::encode_into(u128::from(context_len), &mut prefix) else {
        return Err(SignError::ContextTooLong);
    };
    let Some(encoded_len) = prefix.get(..prefix_len) else {
        return Err(SignError::ContextTooLong);
    };
    let mut xof = Shake256::EMPTY;
    xof.update(MESSAGE_DOMAIN);
    xof.update(&[VERSION, profile]);
    xof.update(encoded_len);
    xof.update(context);
    xof.update(public_key);
    xof.update(message);
    let mut reader = xof.reader();
    reader.squeeze(output);
    Ok(())
}

/// Validates Falcon rotating or fixed-profile signing policy before constructing a signature,
/// returning the validated next commitment.
fn validate_sign_policy(
    profile: PqProfile,
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    generation: u64,
    current: &[u8; COMMITMENT_BYTES],
    next_commitment: &[u8; COMMITMENT_BYTES],
) -> Result<[u8; COMMITMENT_BYTES], SignError> {
    if generation == u64::MAX {
        return Err(SignError::GenerationExhausted);
    }
    let zero = [0_u8; COMMITMENT_BYTES];
    if profile.is_rotating() {
        if *current == zero || *next_commitment == zero || next_commitment == current {
            return Err(SignError::InvalidNextCommitment);
        }
    } else {
        if generation != 0 || next_commitment != current {
            return Err(SignError::InvalidStatelessAuthority);
        }
        let Ok(descriptor) = PqDescriptor::try_new(profile, current) else {
            return Err(SignError::InvalidStatelessAuthority);
        };
        if *account != descriptor.account_id() {
            return Err(SignError::InvalidStatelessAuthority);
        }
    }
    Ok(*next_commitment)
}

/// Checks Falcon proof header fields against independently trusted `authority`, returning the
/// verified next commitment.
fn validate_verify_authority(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    algorithm: u8,
    generation: u64,
    current: &[u8; COMMITMENT_BYTES],
    next_commitment: &[u8; COMMITMENT_BYTES],
    authority: &PqAuthority,
) -> Result<[u8; COMMITMENT_BYTES], VerifyError> {
    let descriptor = &authority.descriptor;
    if authority.generation == u64::MAX {
        return Err(VerifyError::GenerationExhausted);
    }
    if descriptor.profile().is_fixed() && authority.generation != 0 {
        return Err(VerifyError::InvalidStatelessAuthority);
    }
    if *account != descriptor.account_id() {
        return Err(VerifyError::AccountMismatch);
    }
    if algorithm != descriptor.profile().as_byte() {
        return Err(VerifyError::ProfileMismatch);
    }
    if generation != authority.generation {
        return Err(VerifyError::GenerationMismatch);
    }
    if authority.generation == 0
        && authority.expected_commitment != *descriptor.initial_commitment()
    {
        return Err(VerifyError::CommitmentMismatch);
    }
    if *current != authority.expected_commitment {
        return Err(VerifyError::CommitmentMismatch);
    }
    if !descriptor.accepts_next_commitment(&authority.expected_commitment, next_commitment) {
        return Err(VerifyError::InvalidNextCommitment);
    }
    Ok(*next_commitment)
}

/// Reads the 8-byte little-endian generation field at offset 34 of a Falcon header.
fn read_generation(header: &[u8]) -> u64 {
    let Some((_, rest)) = header.split_at_checked(GENERATION_OFFSET) else {
        unreachable!("offset 34 lies within a Falcon header")
    };
    let Some((raw, _)) = rest.split_first_chunk::<8>() else {
        unreachable!("generation is 8 bytes at offset 34")
    };
    u64::from_le_bytes(*raw)
}

/// Writes the 1,003-byte Falcon-512 header fields at the front of `output`.
fn write_header_512(
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
    request: &Sign512Request<'_>,
    output: &mut [u8; SIGNER_ADDRESS_BYTES_512],
) {
    if let Some((account_slot, rest)) = output.split_first_chunk_mut::<{ ss58::ACCOUNT_ID_BYTES }>()
        && let Some((tag_slot, rest)) = rest.split_first_chunk_mut::<2>()
        && let Some((gen_slot, rest)) = rest.split_first_chunk_mut::<8>()
        && let Some((pk_slot, rest)) = rest.split_first_chunk_mut::<PUBLIC_KEY_BYTES_512>()
        && let Some((next_slot, _)) = rest.split_first_chunk_mut::<COMMITMENT_BYTES>()
    {
        *account_slot = *request.account;
        *tag_slot = [VERSION, request.mode.as_byte()];
        *gen_slot = request.generation.to_le_bytes();
        *pk_slot = *public_key;
        *next_slot = *request.next_commitment;
    }
}

/// Writes the 1,899-byte Falcon-1024 header fields at the front of `output`.
fn write_header_1024(
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
    request: &Sign1024Request<'_>,
    output: &mut [u8; SIGNER_ADDRESS_BYTES_1024],
) {
    if let Some((account_slot, rest)) = output.split_first_chunk_mut::<{ ss58::ACCOUNT_ID_BYTES }>()
        && let Some((tag_slot, rest)) = rest.split_first_chunk_mut::<2>()
        && let Some((gen_slot, rest)) = rest.split_first_chunk_mut::<8>()
        && let Some((pk_slot, rest)) = rest.split_first_chunk_mut::<PUBLIC_KEY_BYTES_1024>()
        && let Some((next_slot, _)) = rest.split_first_chunk_mut::<COMMITMENT_BYTES>()
    {
        *account_slot = *request.account;
        *tag_slot = [VERSION, request.mode.as_byte()];
        *gen_slot = request.generation.to_le_bytes();
        *pk_slot = *public_key;
        *next_slot = *request.next_commitment;
    }
}
