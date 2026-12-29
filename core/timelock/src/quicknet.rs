//! The drand quicknet network: its constants, its round arithmetic, and the
//! verification of one of its pulses.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::sha2;

use crate::bls12_381::field::{self, InverseError};
use crate::bls12_381::group::{DecodeError, g1, g2};
use crate::bls12_381::{hash_to_g1, pairing};

/// The domain separation tag of the signatures of quicknet.
pub const DST: &[u8; 43] = b"BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_";

/// The Unix time of round 1.
pub const GENESIS_TIME: u64 = 1_692_803_367;

/// Seconds between two rounds.
pub const PERIOD: u64 = 3;

/// The compressed G2 public key of the network.
pub const PUBLIC_KEY: [u8; g2::COMPRESSED_BYTES] = [
    0x83, 0xCF, 0x0F, 0x28, 0x96, 0xAD, 0xEE, 0x7E, 0xB8, 0xB5, 0xF0, 0x1F, 0xCA, 0xD3, 0x91, 0x22,
    0x12, 0xC4, 0x37, 0xE0, 0x07, 0x3E, 0x91, 0x1F, 0xB9, 0x00, 0x22, 0xD3, 0xE7, 0x60, 0x18, 0x3C,
    0x8C, 0x4B, 0x45, 0x0B, 0x6A, 0x0A, 0x6C, 0x3A, 0xC6, 0xA5, 0x77, 0x6A, 0x2D, 0x10, 0x64, 0x51,
    0x0D, 0x1F, 0xEC, 0x75, 0x8C, 0x92, 0x1C, 0xC2, 0x2B, 0x0E, 0x17, 0xE6, 0x3A, 0xAF, 0x4B, 0xCB,
    0x5E, 0xD6, 0x63, 0x04, 0xDE, 0x9C, 0xF8, 0x09, 0xBD, 0x27, 0x4C, 0xA7, 0x3B, 0xAB, 0x4A, 0xF5,
    0xA6, 0xE9, 0xC7, 0x6A, 0x4B, 0xC0, 0x9E, 0x76, 0xEA, 0xE8, 0x99, 0x1E, 0xF5, 0xEC, 0xE4, 0x5A,
];

/// Why a round has no identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundError {
    /// Round 0 does not exist.
    InvalidRound,
}

impl fmt::Display for RoundError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidRound => "drand quicknet round zero does not exist",
        })
    }
}

impl Error for RoundError {}

/// Why a round has no time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundTimeError {
    /// Round 0 does not exist.
    InvalidRound,
    /// The time of the round does not fit 64 bits.
    Overflow,
}

impl fmt::Display for RoundTimeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidRound => "drand quicknet round zero does not exist",
            Self::Overflow => "drand quicknet round timestamp overflows u64",
        })
    }
}

impl Error for RoundTimeError {}

/// Why a pulse does not verify.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The public key or the signature does not decode to a point of its subgroup.
    Decode(DecodeError),
    /// The public key is the point at infinity.
    InfinityPublicKey,
    /// The signature is the point at infinity.
    InfinitySignature,
    /// Round 0 does not exist.
    InvalidRound,
    /// The product of the Miller values is zero, which no pair of points gives.
    Pairing(InverseError),
    /// The pairing equation does not hold.
    PairingMismatch,
    /// The randomness is not the SHA-256 digest of the signature.
    RandomnessMismatch,
}

impl From<DecodeError> for VerifyError {
    fn from(source: DecodeError) -> Self {
        Self::Decode(source)
    }
}

impl From<InverseError> for VerifyError {
    fn from(source: InverseError) -> Self {
        Self::Pairing(source)
    }
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Decode(_) => "drand quicknet pulse point encoding is invalid",
            Self::InfinityPublicKey => "drand quicknet public key is the point at infinity",
            Self::InfinitySignature => "drand quicknet signature is the point at infinity",
            Self::InvalidRound => "drand quicknet round zero does not exist",
            Self::Pairing(_) => "drand quicknet pairing inversion failed",
            Self::PairingMismatch => "drand quicknet pairing verification failed",
            Self::RandomnessMismatch => "drand quicknet randomness does not match signature digest",
        })
    }
}

impl Error for VerifyError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(source) => Some(source),
            Self::Pairing(source) => Some(source),
            Self::InfinityPublicKey
            | Self::InfinitySignature
            | Self::InvalidRound
            | Self::PairingMismatch
            | Self::RandomnessMismatch => None,
        }
    }
}

/// Returns the first round whose time is at or after `unix_seconds`.
#[must_use]
pub const fn round_at(unix_seconds: u64) -> u64 {
    if unix_seconds <= GENESIS_TIME {
        return 1;
    }
    // reason: `unix_seconds > GENESIS_TIME`, so subtracting `GENESIS_TIME + 1` does not wrap,
    // and `(elapsed - 1) / 3 + 2` stays below `2^64`.
    let since_first = unix_seconds.wrapping_sub(GENESIS_TIME).wrapping_sub(1);
    2_u64.wrapping_add(since_first / PERIOD)
}

/// Returns the Unix time of `round`.
pub const fn round_time(round: u64) -> Result<u64, RoundTimeError> {
    let Some(previous) = round.checked_sub(1) else {
        return Err(RoundTimeError::InvalidRound);
    };
    let Some(elapsed) = previous.checked_mul(PERIOD) else {
        return Err(RoundTimeError::Overflow);
    };
    match GENESIS_TIME.checked_add(elapsed) {
        Some(time) => Ok(time),
        None => Err(RoundTimeError::Overflow),
    }
}

// laws: unverified -- hashes round bytes through foreign sha256_public
/// Returns the message that the network signs for `round`: the SHA-256 digest of the round as
/// 8 big-endian bytes.
pub fn round_identity(round: u64) -> Result<[u8; sha2::SHA256_DIGEST_BYTES], RoundError> {
    if round == 0 {
        return Err(RoundError::InvalidRound);
    }
    let mut identity = [0; sha2::SHA256_DIGEST_BYTES];
    sha2::sha256_public(&round.to_be_bytes(), &mut identity);
    Ok(identity)
}

// laws: unverified -- hashes and pairs pulse through foreign crypto and timing crates
/// Verifies the pulse of `round` against a public key and returns its decoded signature.
pub fn verify(
    public_key: &[u8; g2::COMPRESSED_BYTES],
    signature_bytes: &[u8; field::FP_BYTES],
    round: u64,
    randomness: &[u8; sha2::SHA256_DIGEST_BYTES],
    scratch: &mut pairing::SecretScratch,
) -> Result<g1::SubgroupPoint, VerifyError> {
    let message =
        round_identity(round).map_err(|RoundError::InvalidRound| VerifyError::InvalidRound)?;
    let decoded_public_key = g2::decode_compressed(public_key)?;
    if decoded_public_key.point().infinity {
        return Err(VerifyError::InfinityPublicKey);
    }
    let signature = g1::decode_compressed(signature_bytes)?;
    if signature.point().infinity {
        return Err(VerifyError::InfinitySignature);
    }
    let mut expected_randomness = [0; sha2::SHA256_DIGEST_BYTES];
    sha2::sha256_public(signature_bytes, &mut expected_randomness);
    if !bittensor_timing::eql(&expected_randomness, randomness) {
        return Err(VerifyError::RandomnessMismatch);
    }
    let message_on_curve = hash_to_g1::hash(&message, DST);
    let equal = pairing::equal_pairs(
        signature.point(),
        &g2::GENERATOR,
        message_on_curve.point(),
        decoded_public_key.point(),
        scratch,
    )?;
    if !equal {
        return Err(VerifyError::PairingMismatch);
    }
    Ok(signature)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invalid_round_is_rejected_before_decoding() {
        let mut scratch = pairing::SecretScratch::ZERO;
        assert_eq!(
            verify(
                &[0; g2::COMPRESSED_BYTES],
                &[0; field::FP_BYTES],
                0,
                &[0; sha2::SHA256_DIGEST_BYTES],
                &mut scratch
            )
            .unwrap_err(),
            VerifyError::InvalidRound
        );
    }

    #[test]
    fn round_arithmetic_uses_the_network_constants() {
        assert_eq!(round_at(GENESIS_TIME - 1), 1);
        assert_eq!(round_at(GENESIS_TIME), 1);
        assert_eq!(round_at(GENESIS_TIME + 1), 2);
        assert_eq!(round_at(GENESIS_TIME + PERIOD), 2);
        assert_eq!(round_at(u64::MAX), 6_148_914_690_672_249_417);
        assert_eq!(round_time(2), Ok(GENESIS_TIME + PERIOD));
        assert_eq!(round_time(0), Err(RoundTimeError::InvalidRound));
        assert_eq!(round_time(u64::MAX), Err(RoundTimeError::Overflow));
        assert_eq!(round_identity(0), Err(RoundError::InvalidRound));
    }

    #[test]
    fn the_public_key_decodes_to_a_finite_point_of_g2() {
        let key = g2::decode_compressed(&PUBLIC_KEY).unwrap();
        assert!(!key.point().infinity);
        assert_eq!(g2::encode_compressed(key.point()), PUBLIC_KEY);
    }
}
