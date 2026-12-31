//! Exact `v607` `SubtensorSignature` (`0..=8`) SCALE encoding, zero-copy decoding, and complete
//! signed v4 extrinsic framing (`MultiAddress::Id` + `SubtensorSignature`).

use core::error::Error;
use core::fmt;

use bittensor_crypto::mldsa::{self, ml44};
use bittensor_crypto::secp256k1::ecdsa;
use bittensor_crypto::{ed25519, p384, slhdsa, sr25519};
use bittensor_scale::compact::{self, CompactError};

use crate::pq_keys::{self, KeyAlg};

/// SCALE variant index of `SubtensorSignature::Ed25519`.
pub const TAG_ED25519: u8 = 0;

/// SCALE variant index of `SubtensorSignature::Sr25519`.
pub const TAG_SR25519: u8 = 1;

/// SCALE variant index of `SubtensorSignature::Ecdsa`.
pub const TAG_ECDSA: u8 = 2;

/// SCALE variant index of `SubtensorSignature::PqMlDsa65`.
pub const TAG_PQ_ML_DSA_65: u8 = 3;

/// SCALE variant index of `SubtensorSignature::P384Rolling`.
pub const TAG_P384_ROLLING: u8 = 4;

/// SCALE variant index of `SubtensorSignature::PqMlDsa65Reveal`.
pub const TAG_PQ_ML_DSA_65_REVEAL: u8 = 5;

/// SCALE variant index of `SubtensorSignature::PqSlhDsaShake128s`.
pub const TAG_PQ_SLH_DSA_SHAKE_128S: u8 = 6;

/// SCALE variant index of `SubtensorSignature::P384RollingTransition`.
pub const TAG_P384_ROLLING_TRANSITION: u8 = 7;

/// SCALE variant index of `SubtensorSignature::PqMlDsa44`.
pub const TAG_PQ_ML_DSA_44: u8 = 8;

/// Signed v4 extrinsic version byte (`0x84`).
const SIGNED_V4_VERSION_BYTE: u8 = 0x84;

/// SCALE variant tag of `MultiAddress::Id` on Subtensor `v607`.
const MULTI_ADDRESS_ID_TAG: u8 = 0;

/// Bytes of signed v4 extrinsic header (`version(1) + MultiAddress::Id(1 + 32) = 34`).
const SIGNED_V4_HEADER_BYTES: usize = 1 + 1 + pq_keys::HASH32_BYTES;

/// Exact SCALE-encoded length of `SubtensorSignature::PqMlDsa65` (`3,344` bytes).
pub const PQ_ML_DSA_65_ENCODED_BYTES: usize =
    1 + pq_keys::HASH32_BYTES + 2 + mldsa::SIGNATURE_BYTES;

/// Exact SCALE-encoded length of `SubtensorSignature::P384Rolling` (`178` bytes).
pub const P384_ROLLING_ENCODED_BYTES: usize =
    1 + p384::PUBLIC_KEY_BYTES + p384::SIGNATURE_BYTES + pq_keys::HASH32_BYTES;

/// Exact SCALE-encoded length of `SubtensorSignature::PqMlDsa65Reveal` (`5,298` bytes).
pub const PQ_ML_DSA_65_REVEAL_ENCODED_BYTES: usize =
    1 + pq_keys::HASH32_BYTES + 2 + mldsa::PUBLIC_KEY_BYTES + 2 + mldsa::SIGNATURE_BYTES;

/// Exact SCALE-encoded length of `SubtensorSignature::PqSlhDsaShake128s` (`7,891` bytes).
pub const PQ_SLH_DSA_ENCODED_BYTES: usize = 1 + pq_keys::HASH32_BYTES + 2 + slhdsa::SIGNATURE_BYTES;

/// Exact SCALE-encoded length of `SubtensorSignature::P384RollingTransition` (`179` bytes).
pub const P384_ROLLING_TRANSITION_ENCODED_BYTES: usize =
    1 + p384::PUBLIC_KEY_BYTES + p384::SIGNATURE_BYTES + 1 + pq_keys::HASH32_BYTES;

/// Exact SCALE-encoded length of `SubtensorSignature::PqMlDsa44` (`2,455` bytes).
pub const PQ_ML_DSA_44_ENCODED_BYTES: usize = 1 + pq_keys::HASH32_BYTES + 2 + ml44::SIGNATURE_BYTES;

const _: () = assert!(
    PQ_ML_DSA_65_ENCODED_BYTES == 3_344
        && P384_ROLLING_ENCODED_BYTES == 178
        && PQ_ML_DSA_65_REVEAL_ENCODED_BYTES == 5_298
        && PQ_SLH_DSA_ENCODED_BYTES == 7_891
        && P384_ROLLING_TRANSITION_ENCODED_BYTES == 179
        && PQ_ML_DSA_44_ENCODED_BYTES == 2_455,
    "SubtensorSignature SCALE encoded lengths match common::pq_signature"
);

/// Borrowed view of any `SubtensorSignature` variant (`0..=8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtensorSignature<'bytes> {
    /// Variant `0`: Ed25519 signature (`64` bytes).
    Ed25519(&'bytes [u8; ed25519::SIGNATURE_BYTES]),
    /// Variant `1`: Sr25519 signature (`64` bytes).
    Sr25519(&'bytes [u8; sr25519::SIGNATURE_BYTES]),
    /// Variant `2`: secp256k1 recoverable ECDSA signature (`65` bytes).
    Ecdsa(&'bytes [u8; ecdsa::SIGNATURE_BYTES]),
    /// Variant `3`: Bound ML-DSA-65 signature (`signer[32]` + `BoundedVec<u8, 3309>`).
    PqMlDsa65 {
        /// Account matching `MultiAddress::Id`.
        signer: &'bytes [u8; pq_keys::HASH32_BYTES],
        /// 3,309-byte ML-DSA-65 signature.
        signature: &'bytes [u8; mldsa::SIGNATURE_BYTES],
    },
    /// Variant `4`: Rolling P-384 commitment signature (`pubkey[49]`, `sig[96]`, `next[32]`).
    P384Rolling {
        /// 49-byte compressed SEC1 P-384 public key matching current commitment.
        public_key: &'bytes [u8; p384::PUBLIC_KEY_BYTES],
        /// 96-byte canonical low-S P-384 ECDSA signature.
        signature: &'bytes [u8; p384::SIGNATURE_BYTES],
        /// Next rolling P-384 commitment hash (nonzero).
        next: &'bytes [u8; pq_keys::HASH32_BYTES],
    },
    /// Variant `5`: First-spend commitment reveal for ML-DSA-65 (`signer`, `pubkey`, `sig`).
    PqMlDsa65Reveal {
        /// Account matching `MultiAddress::Id`.
        signer: &'bytes [u8; pq_keys::HASH32_BYTES],
        /// 1,952-byte ML-DSA-65 public key matching the committed hash.
        public_key: &'bytes [u8; mldsa::PUBLIC_KEY_BYTES],
        /// 3,309-byte ML-DSA-65 signature.
        signature: &'bytes [u8; mldsa::SIGNATURE_BYTES],
    },
    /// Variant `6`: Bound `SLH-DSA-SHAKE-128s` signature (`signer[32]` + `BoundedVec<u8, 7856>`).
    PqSlhDsaShake128s {
        /// Account matching `MultiAddress::Id`.
        signer: &'bytes [u8; pq_keys::HASH32_BYTES],
        /// 7,856-byte `SLH-DSA-SHAKE-128s` signature.
        signature: &'bytes [u8; slhdsa::SIGNATURE_BYTES],
    },
    /// Variant `7`: Rolling P-384 algorithm-tagged transition (`pubkey`, `sig`, `next_alg`,
    /// `next_hash`).
    P384RollingTransition {
        /// 49-byte compressed SEC1 P-384 public key matching current commitment.
        public_key: &'bytes [u8; p384::PUBLIC_KEY_BYTES],
        /// 96-byte canonical low-S P-384 ECDSA signature.
        signature: &'bytes [u8; p384::SIGNATURE_BYTES],
        /// Protocol byte (`KeyAlg::protocol_byte()`): `0` (`P384Rolling`) or `1` (`MlDsa65`).
        next_alg: u8,
        /// Next commitment hash (nonzero).
        next_hash: &'bytes [u8; pq_keys::HASH32_BYTES],
    },
    /// Variant `8`: Bound ML-DSA-44 signature (`signer[32]` + `BoundedVec<u8, 2420>`).
    PqMlDsa44 {
        /// Account matching `MultiAddress::Id`.
        signer: &'bytes [u8; pq_keys::HASH32_BYTES],
        /// 2,420-byte ML-DSA-44 signature.
        signature: &'bytes [u8; ml44::SIGNATURE_BYTES],
    },
}

/// A [`SubtensorSignature`] validated against a specific `MultiAddress::Id` account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountSignature<'bytes> {
    /// Permanent 32-byte account identifier matching `MultiAddress::Id`.
    account: &'bytes [u8; pq_keys::HASH32_BYTES],
    /// Validated signature bound to `account`.
    signature: SubtensorSignature<'bytes>,
}

impl AccountSignature<'_> {
    /// Returns the exact encoded length of a signed v4 extrinsic carrying this account signature.
    // laws: unverified -- computes SCALE compact prefix length via foreign bittensor_scale
    #[must_use]
    pub fn extrinsic_len(&self, extension_len: usize, call_len: usize) -> Option<usize> {
        signed_extrinsic_len(&self.signature, extension_len, call_len)
    }

    /// Writes `Compact(body_len) || 0x84 || MultiAddress::Id(account) || signature || extension ||
    /// call` into `output`.
    // laws: unverified -- encodes compact length and copies slices into caller buffer
    pub fn encode_extrinsic(
        &self,
        extension: &[u8],
        call: &[u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let body_len = SIGNED_V4_HEADER_BYTES
            .checked_add(self.signature.encoded_len())
            .and_then(|total| total.checked_add(extension.len()))
            .and_then(|total| total.checked_add(call.len()))
            .ok_or(EncodeError::LengthOverflow)?;
        let body_u32 = u32::try_from(body_len).map_err(|_overflow| EncodeError::LengthOverflow)?;
        let prefix_len = compact::byte_len(u128::from(body_u32));
        let required = prefix_len.checked_add(body_len).ok_or(EncodeError::LengthOverflow)?;
        if output.len() < required {
            return Err(EncodeError::BufferTooShort { required });
        }

        let mut cursor = compact::encode_into(u128::from(body_u32), output)
            .map_err(|_compact_error| EncodeError::BufferTooShort { required })?;
        write_slice(&[SIGNED_V4_VERSION_BYTE, MULTI_ADDRESS_ID_TAG], &mut cursor, output);
        write_slice(self.account, &mut cursor, output);
        let sig_slice = output.get_mut(cursor..).ok_or(EncodeError::BufferTooShort { required })?;
        let sig_written = self.signature.encode_into(sig_slice)?;
        cursor = cursor.wrapping_add(sig_written);
        write_slice(extension, &mut cursor, output);
        write_slice(call, &mut cursor, output);
        Ok(cursor)
    }
}

/// Errors encoding a `SubtensorSignature` or signed v4 extrinsic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Destination buffer is shorter than the required byte count.
    BufferTooShort {
        /// Exact bytes required.
        required: usize,
    },
    /// `P384Rolling` or `P384RollingTransition` carries a zero next hash or invalid `next_alg`.
    InvalidCommitment,
    /// Extrinsic body exceeds `u32::MAX` or length arithmetic overflows.
    LengthOverflow,
    /// Embedded PQ `signer` does not equal the extrinsic's `MultiAddress::Id` account.
    SignerMismatch,
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::BufferTooShort { required: _ } => "output buffer is too short",
            Self::InvalidCommitment => "invalid rolling next commitment or algorithm tag",
            Self::LengthOverflow => "encoded extrinsic length overflows u32",
            Self::SignerMismatch => "embedded PQ signer does not match extrinsic account",
        })
    }
}

impl Error for EncodeError {}

/// Errors decoding a `SubtensorSignature` from SCALE wire bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Compact byte-vector length does not match the exact algorithm size.
    InvalidLength,
    /// Input ended before the complete signature was read.
    UnexpectedEnd,
    /// Variant discriminant is not in `0..=8`.
    UnknownVariant,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidLength => "invalid bounded vector length inside SubtensorSignature",
            Self::UnexpectedEnd => "unexpected end of input while decoding SubtensorSignature",
            Self::UnknownVariant => "unknown SubtensorSignature variant discriminant",
        })
    }
}

impl Error for DecodeError {}

/// Encodes a compact length prefix (`64..16_384`, 2-byte SCALE compact mode `01`) into `output`.
const fn compact_two_byte(value: usize) -> [u8; 2] {
    let shifted = (value << 2_u32) | 0x01;
    let [b0, b1, ..] = shifted.to_le_bytes();
    [b0, b1]
}

/// Appends `bytes` into `output` at `*cursor`.
fn write_slice(bytes: &[u8], cursor: &mut usize, output: &mut [u8]) {
    let end = cursor.wrapping_add(bytes.len());
    if let Some(slot) = output.get_mut(*cursor..end) {
        // reason: `slot` was sliced to `bytes.len()`, so both sides have identical length.
        for (target, &source) in slot.iter_mut().zip(bytes.iter()) {
            *target = source;
        }
    }
    *cursor = end;
}

/// Reads an exact fixed-size byte array from the front of `input`.
fn take_array<const N: usize>(input: &[u8]) -> Result<(&[u8; N], &[u8]), DecodeError> {
    input.split_first_chunk::<N>().ok_or(DecodeError::UnexpectedEnd)
}

/// Reads a SCALE `BoundedVec<u8, N>` whose length must equal `N` exactly (`64..16_384`).
fn take_exact_bounded<const N: usize>(input: &[u8]) -> Result<(&[u8; N], &[u8]), DecodeError> {
    let (decoded_len, rest) = compact::decode::<u32>(input).map_err(|failure| match failure {
        CompactError::UnexpectedEnd => DecodeError::UnexpectedEnd,
        CompactError::Malformed | CompactError::NonMinimal | CompactError::ValueTooLarge => {
            DecodeError::InvalidLength
        }
    })?;
    if usize::try_from(decoded_len).ok() != Some(N) {
        return Err(DecodeError::InvalidLength);
    }
    take_array::<N>(rest)
}

impl<'bytes> SubtensorSignature<'bytes> {
    /// Zero-copy SCALE decode of any `SubtensorSignature` (`0..=8`), returning `(sig, remainder)`.
    // laws: unverified -- splits byte slices and decodes compact lengths
    pub fn decode(input: &'bytes [u8]) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let Some((&tag, rest)) = input.split_first() else {
            return Err(DecodeError::UnexpectedEnd);
        };
        match tag {
            TAG_ED25519 => {
                let (sig, tail) = take_array::<{ ed25519::SIGNATURE_BYTES }>(rest)?;
                Ok((Self::Ed25519(sig), tail))
            }
            TAG_SR25519 => {
                let (sig, tail) = take_array::<{ sr25519::SIGNATURE_BYTES }>(rest)?;
                Ok((Self::Sr25519(sig), tail))
            }
            TAG_ECDSA => {
                let (sig, tail) = take_array::<{ ecdsa::SIGNATURE_BYTES }>(rest)?;
                Ok((Self::Ecdsa(sig), tail))
            }
            TAG_PQ_ML_DSA_65 => {
                let (signer, after_signer) = take_array::<{ pq_keys::HASH32_BYTES }>(rest)?;
                let (signature, tail) =
                    take_exact_bounded::<{ mldsa::SIGNATURE_BYTES }>(after_signer)?;
                Ok((Self::PqMlDsa65 { signer, signature }, tail))
            }
            TAG_P384_ROLLING => {
                let (public_key, after_pk) = take_array::<{ p384::PUBLIC_KEY_BYTES }>(rest)?;
                let (signature, after_sig) = take_array::<{ p384::SIGNATURE_BYTES }>(after_pk)?;
                let (next, tail) = take_array::<{ pq_keys::HASH32_BYTES }>(after_sig)?;
                Ok((Self::P384Rolling { public_key, signature, next }, tail))
            }
            TAG_PQ_ML_DSA_65_REVEAL => {
                let (signer, after_signer) = take_array::<{ pq_keys::HASH32_BYTES }>(rest)?;
                let (public_key, after_pk) =
                    take_exact_bounded::<{ mldsa::PUBLIC_KEY_BYTES }>(after_signer)?;
                let (signature, tail) = take_exact_bounded::<{ mldsa::SIGNATURE_BYTES }>(after_pk)?;
                Ok((Self::PqMlDsa65Reveal { signer, public_key, signature }, tail))
            }
            TAG_PQ_SLH_DSA_SHAKE_128S => {
                let (signer, after_signer) = take_array::<{ pq_keys::HASH32_BYTES }>(rest)?;
                let (signature, tail) =
                    take_exact_bounded::<{ slhdsa::SIGNATURE_BYTES }>(after_signer)?;
                Ok((Self::PqSlhDsaShake128s { signer, signature }, tail))
            }
            TAG_P384_ROLLING_TRANSITION => {
                let (public_key, after_pk) = take_array::<{ p384::PUBLIC_KEY_BYTES }>(rest)?;
                let (signature, after_sig) = take_array::<{ p384::SIGNATURE_BYTES }>(after_pk)?;
                let Some((&next_alg, after_alg)) = after_sig.split_first() else {
                    return Err(DecodeError::UnexpectedEnd);
                };
                let (next_hash, tail) = take_array::<{ pq_keys::HASH32_BYTES }>(after_alg)?;
                Ok((
                    Self::P384RollingTransition { public_key, signature, next_alg, next_hash },
                    tail,
                ))
            }
            TAG_PQ_ML_DSA_44 => {
                let (signer, after_signer) = take_array::<{ pq_keys::HASH32_BYTES }>(rest)?;
                let (signature, tail) =
                    take_exact_bounded::<{ ml44::SIGNATURE_BYTES }>(after_signer)?;
                Ok((Self::PqMlDsa44 { signer, signature }, tail))
            }
            _ => Err(DecodeError::UnknownVariant),
        }
    }

    /// Returns the exact SCALE-encoded length in bytes.
    #[must_use]
    pub const fn encoded_len(&self) -> usize {
        match *self {
            Self::Ed25519(_) => 1 + ed25519::SIGNATURE_BYTES,
            Self::Sr25519(_) => 1 + sr25519::SIGNATURE_BYTES,
            Self::Ecdsa(_) => 1 + ecdsa::SIGNATURE_BYTES,
            Self::PqMlDsa65 { signer: _, signature: _ } => PQ_ML_DSA_65_ENCODED_BYTES,
            Self::P384Rolling { public_key: _, signature: _, next: _ } => {
                P384_ROLLING_ENCODED_BYTES
            }
            Self::PqMlDsa65Reveal { signer: _, public_key: _, signature: _ } => {
                PQ_ML_DSA_65_REVEAL_ENCODED_BYTES
            }
            Self::PqSlhDsaShake128s { signer: _, signature: _ } => PQ_SLH_DSA_ENCODED_BYTES,
            Self::P384RollingTransition {
                public_key: _,
                signature: _,
                next_alg: _,
                next_hash: _,
            } => P384_ROLLING_TRANSITION_ENCODED_BYTES,
            Self::PqMlDsa44 { signer: _, signature: _ } => PQ_ML_DSA_44_ENCODED_BYTES,
        }
    }

    /// Validates this signature against `account` and returns a bound [`AccountSignature`].
    ///
    /// Rejects PQ `signer != account`, all-zero next commitments, unsupported transition target
    /// algorithms, and rolling next commitments that repeat the current P-384 key's commitment.
    // laws: unverified -- hashes current P-384 public key via foreign bittensor_crypto
    pub fn bind(
        &self,
        account: &'bytes [u8; pq_keys::HASH32_BYTES],
    ) -> Result<AccountSignature<'bytes>, EncodeError> {
        match *self {
            Self::PqMlDsa65 { signer, signature: _ }
            | Self::PqMlDsa65Reveal { signer, public_key: _, signature: _ }
            | Self::PqSlhDsaShake128s { signer, signature: _ }
            | Self::PqMlDsa44 { signer, signature: _ } => {
                if signer != account {
                    return Err(EncodeError::SignerMismatch);
                }
            }
            Self::P384Rolling { public_key, signature: _, next } => {
                let current = pq_keys::key_commitment(KeyAlg::P384Rolling, public_key).hash;
                if *next == [0_u8; pq_keys::HASH32_BYTES] || *next == current {
                    return Err(EncodeError::InvalidCommitment);
                }
            }
            Self::P384RollingTransition { public_key, signature: _, next_alg, next_hash } => {
                let Some(alg) = KeyAlg::parse_protocol_byte(next_alg) else {
                    return Err(EncodeError::InvalidCommitment);
                };
                if *next_hash == [0_u8; pq_keys::HASH32_BYTES]
                    || !matches!(alg, KeyAlg::P384Rolling | KeyAlg::MlDsa65)
                {
                    return Err(EncodeError::InvalidCommitment);
                }
                if alg == KeyAlg::P384Rolling
                    && *next_hash == pq_keys::key_commitment(KeyAlg::P384Rolling, public_key).hash
                {
                    return Err(EncodeError::InvalidCommitment);
                }
            }
            Self::Ed25519(_) | Self::Sr25519(_) | Self::Ecdsa(_) => {}
        }
        Ok(AccountSignature { account, signature: *self })
    }

    /// SCALE-encodes this signature into `output`, returning the exact written byte count.
    // laws: unverified -- copies byte slices into caller buffer
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, EncodeError> {
        let required = self.encoded_len();
        if output.len() < required {
            return Err(EncodeError::BufferTooShort { required });
        }
        let mut cursor: usize = 0;
        match *self {
            Self::Ed25519(sig) => {
                write_slice(&[TAG_ED25519], &mut cursor, output);
                write_slice(sig, &mut cursor, output);
            }
            Self::Sr25519(sig) => {
                write_slice(&[TAG_SR25519], &mut cursor, output);
                write_slice(sig, &mut cursor, output);
            }
            Self::Ecdsa(sig) => {
                write_slice(&[TAG_ECDSA], &mut cursor, output);
                write_slice(sig, &mut cursor, output);
            }
            Self::PqMlDsa65 { signer, signature } => {
                write_slice(&[TAG_PQ_ML_DSA_65], &mut cursor, output);
                write_slice(signer, &mut cursor, output);
                write_slice(&compact_two_byte(mldsa::SIGNATURE_BYTES), &mut cursor, output);
                write_slice(signature, &mut cursor, output);
            }
            Self::P384Rolling { public_key, signature, next } => {
                write_slice(&[TAG_P384_ROLLING], &mut cursor, output);
                write_slice(public_key, &mut cursor, output);
                write_slice(signature, &mut cursor, output);
                write_slice(next, &mut cursor, output);
            }
            Self::PqMlDsa65Reveal { signer, public_key, signature } => {
                write_slice(&[TAG_PQ_ML_DSA_65_REVEAL], &mut cursor, output);
                write_slice(signer, &mut cursor, output);
                write_slice(&compact_two_byte(mldsa::PUBLIC_KEY_BYTES), &mut cursor, output);
                write_slice(public_key, &mut cursor, output);
                write_slice(&compact_two_byte(mldsa::SIGNATURE_BYTES), &mut cursor, output);
                write_slice(signature, &mut cursor, output);
            }
            Self::PqSlhDsaShake128s { signer, signature } => {
                write_slice(&[TAG_PQ_SLH_DSA_SHAKE_128S], &mut cursor, output);
                write_slice(signer, &mut cursor, output);
                write_slice(&compact_two_byte(slhdsa::SIGNATURE_BYTES), &mut cursor, output);
                write_slice(signature, &mut cursor, output);
            }
            Self::P384RollingTransition { public_key, signature, next_alg, next_hash } => {
                write_slice(&[TAG_P384_ROLLING_TRANSITION], &mut cursor, output);
                write_slice(public_key, &mut cursor, output);
                write_slice(signature, &mut cursor, output);
                write_slice(&[next_alg], &mut cursor, output);
                write_slice(next_hash, &mut cursor, output);
            }
            Self::PqMlDsa44 { signer, signature } => {
                write_slice(&[TAG_PQ_ML_DSA_44], &mut cursor, output);
                write_slice(signer, &mut cursor, output);
                write_slice(&compact_two_byte(ml44::SIGNATURE_BYTES), &mut cursor, output);
                write_slice(signature, &mut cursor, output);
            }
        }
        Ok(cursor)
    }
}

/// Returns the exact encoded length of a signed v4 extrinsic carrying `MultiAddress::Id` and
/// `signature`.
// laws: unverified -- computes SCALE compact prefix length via foreign bittensor_scale
#[must_use]
pub fn signed_extrinsic_len(
    signature: &SubtensorSignature<'_>,
    extension_len: usize,
    call_len: usize,
) -> Option<usize> {
    let body_len = SIGNED_V4_HEADER_BYTES
        .checked_add(signature.encoded_len())?
        .checked_add(extension_len)?
        .checked_add(call_len)?;
    let body_u32 = u32::try_from(body_len).ok()?;
    let prefix_len = compact::byte_len(u128::from(body_u32));
    prefix_len.checked_add(body_len)
}

/// Validates and writes a signed v4 extrinsic carrying `MultiAddress::Id` and `signature`.
///
/// Emits `Compact(body_len) || 0x84 || MultiAddress::Id(account) || signature || extension ||
/// call` into `output`, checking PQ signer equality and rolling commitment validity before writing.
// laws: unverified -- delegates to AccountSignature::bind and encode_extrinsic
pub fn encode_signed_extrinsic(
    account: &[u8; pq_keys::HASH32_BYTES],
    signature: &SubtensorSignature<'_>,
    extension: &[u8],
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    signature.bind(account)?.encode_extrinsic(extension, call, output)
}
