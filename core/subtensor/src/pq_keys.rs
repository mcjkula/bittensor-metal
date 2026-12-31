//! Subtensor `v607` `pallet-pq-keys` protocol definitions and payload builders.
//!
//! Covers key schemes (`PqScheme`), algorithm commitments (`KeyAlg`, `KeyCommitment`),
//! deterministic seed and scalar derivation, native and H160 EIP-191 binding payloads, migrated
//! transaction payloads, streaming sign and verify, and `SubtensorSignature` (`0..=8`) framing.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::keccak::Shake256;
use bittensor_crypto::{p384, slhdsa};
use bittensor_runtime::message::Payload;
use zeroize::Zeroizing;

pub mod sign;
pub mod signature;
#[cfg(test)]
mod tests;

/// Fixed 31-byte prefix of account-bound `pallet-pq-keys` transaction signing payloads (encoded as
/// a fixed array with no SCALE length prefix).
pub const MIGRATED_TX_DOMAIN: &[u8; 31] = b"bittensor/pq-keys/account-tx/v2";

/// FIPS 204 / FIPS 205 pure-mode context string for `pallet-pq-keys` transactions (`32` bytes).
pub const PQ_TRANSACTION_CONTEXT: &[u8] = b"bittensor/pq-keys/v1/transaction";

/// Domain separator for `key_commitment` (`BLAKE2b-256(domain || [protocol_byte] || public)`).
pub const KEY_COMMITMENT_DOMAIN: &[u8] = b"bittensor/pq-keys/commitment/v1";

/// Legacy fixed 17-byte binding domain for `PqScheme::MlDsa65`.
pub const ML_DSA_65_BINDING_DOMAIN: &[u8; 17] = b"bittensor/pq-bind";

/// Fixed 27-byte binding domain for `PqScheme::MlDsa44`.
pub const ML_DSA_44_BINDING_DOMAIN: &[u8; 27] = b"bittensor/pq-bind/ml-dsa-44";

/// Fixed 36-byte binding domain for `PqScheme::SlhDsaShake128s`.
pub const SLH_BINDING_DOMAIN: &[u8; 36] = b"bittensor/pq-bind/slh-dsa-shake-128s";

/// Fixed 22-byte binding domain for H160 ML-DSA-65 bindings.
pub const H160_BIND_DOMAIN: &[u8; 22] = b"bittensor/pq-bind-h160";

/// Domain separator for H160 commitment bindings.
pub const H160_COMMITMENT_BIND_DOMAIN: &[u8] = b"bittensor/pq-bind-h160-commitment";

/// Domain separator for `SubtensorSignature::P384Rolling` SHA-384 prehashing.
pub const P384_TRANSACTION_DOMAIN: &[u8] = b"bittensor/p384-rolling/v1/transaction";

/// Domain separator for `SubtensorSignature::P384RollingTransition` SHA-384 prehashing.
pub const P384_TRANSITION_DOMAIN: &[u8] = b"bittensor/p384-rolling/v1/transition";

/// Domain separator for deterministic P-384 rolling key derivation (`BLAKE2b-512`).
pub const P384_DERIVATION_DOMAIN: &[u8] = b"bittensor/p384-rolling/v1";

/// Domain separator for deterministic ML-DSA-65 seed derivation (`BLAKE2b-256`).
pub const ML_DSA_65_DERIVATION_DOMAIN: &[u8] = b"bittensor/ml-dsa-65";

/// Domain separator for deterministic ML-DSA-44 seed derivation (`BLAKE2b-256`).
pub const ML_DSA_44_DERIVATION_DOMAIN: &[u8] = b"bittensor/ml-dsa-44";

/// Domain separator for deterministic `SLH-DSA-SHAKE-128s` 48-byte seed derivation (`SHAKE256`).
pub const SLH_DSA_DERIVATION_DOMAIN: &[u8] = b"bittensor/slh-dsa-shake-128s/v1";

/// Protocol tag reserved for rotating Hashed V1 Sr25519 keys.
pub const KEY_ALG_HASHED_V1_SR25519: u8 = 3;

/// Protocol tag reserved for rotating Hashed V1 Ed25519 keys.
pub const KEY_ALG_HASHED_V1_ED25519: u8 = 4;

/// Non-colliding protocol tag of `KeyAlg::MlDsa44` (`5`, distinct from its SCALE index `3`).
pub const PQ_SCHEME_ML_DSA_44: u8 = 5;

/// Exact byte length of [`h160_bind_pq_payload`] (`32 + 20 + 22 = 74`).
pub const H160_BIND_PQ_PAYLOAD_BYTES: usize = 74;

/// Exact byte length of [`h160_bind_message`] (`243` ASCII bytes).
pub const H160_BIND_MESSAGE_BYTES: usize = 243;

/// Maximum byte length of [`h160_commitment_bind_message`] (`264` ASCII bytes for
/// `slh-dsa-shake-128s`).
pub const H160_COMMITMENT_BIND_MAX_BYTES: usize = 264;

/// Maximum byte length of [`bind_pq_payload`] (`32 + 32 + 36 = 100` bytes for `SlhDsaShake128s`).
pub const BIND_PQ_PAYLOAD_MAX_BYTES: usize = 100;

/// Bytes of a 32-byte Substrate account ID, hash, or mini-secret.
pub(crate) const HASH32_BYTES: usize = 32;

/// Bytes of an Ethereum H160 address.
const H160_BYTES: usize = 20;

/// Bytes of a BLAKE2b-512 digest used for P-384 rolling scalar derivation.
const BLAKE2B_512_BYTES: usize = 64;

/// Lowercase hexadecimal digits per byte alphabet length.
const HEX_ALPHABET_BYTES: usize = 16;

/// ASCII hex characters representing a 32-byte hash (`32 * 2 = 64`).
const HASH32_HEX_BYTES: usize = 64;

/// ASCII hex characters representing a 20-byte H160 address (`20 * 2 = 40`).
const H160_HEX_BYTES: usize = 40;

/// Fixed prefix/label byte count of [`h160_commitment_bind_message`] excluding `alg.label()`.
const H160_COMMITMENT_FIXED_BYTES: usize = H160_COMMITMENT_BIND_DOMAIN.len()
    + b"\ngenesis: 0x".len()
    + HASH32_HEX_BYTES
    + b"\naddress: 0x".len()
    + H160_HEX_BYTES
    + b"\nalg: ".len()
    + b"\ncommitment: 0x".len()
    + HASH32_HEX_BYTES;

/// Lowercase hexadecimal alphabet matching upstream `hex::encode`.
const HEX_LOWER: &[u8; HEX_ALPHABET_BYTES] = b"0123456789abcdef";

/// Buffer capacity error for variable-length message or payload encoders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferError {
    /// Destination buffer is shorter than the required byte count.
    BufferTooShort {
        /// Exact bytes required.
        required: usize,
    },
    /// Total encoded length overflows `usize`.
    LengthOverflow,
}

impl fmt::Display for BufferError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::BufferTooShort { required: _ } => f.write_str("output buffer is too short"),
            Self::LengthOverflow => f.write_str("encoded length overflows usize"),
        }
    }
}

impl Error for BufferError {}

/// Explicit `pallet-pq-keys::PqScheme` enum with exact Subtensor `v607` SCALE indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PqScheme {
    /// FIPS 204 ML-DSA-65 (SCALE index `0`).
    MlDsa65,
    /// FIPS 205 `SLH-DSA-SHAKE-128s` (SCALE index `1`).
    SlhDsaShake128s,
    /// FIPS 204 ML-DSA-44 (SCALE index `2`).
    MlDsa44,
}

impl PqScheme {
    /// Parses a SCALE discriminant byte (`0`, `1`, or `2`).
    #[must_use]
    pub const fn parse_scale_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::MlDsa65),
            1 => Some(Self::SlhDsaShake128s),
            2 => Some(Self::MlDsa44),
            _ => None,
        }
    }

    /// Returns the SCALE discriminant byte (`0`, `1`, or `2`).
    #[must_use]
    pub const fn scale_index(self) -> u8 {
        match self {
            Self::MlDsa65 => 0,
            Self::SlhDsaShake128s => 1,
            Self::MlDsa44 => 2,
        }
    }

    /// Returns the exact encoded public-key length in bytes.
    #[must_use]
    pub const fn public_key_bytes(self) -> usize {
        match self {
            Self::MlDsa65 => bittensor_crypto::mldsa::PUBLIC_KEY_BYTES,
            Self::SlhDsaShake128s => slhdsa::PUBLIC_KEY_BYTES,
            Self::MlDsa44 => bittensor_crypto::mldsa::ml44::PUBLIC_KEY_BYTES,
        }
    }

    /// Returns the exact encoded signature length in bytes.
    #[must_use]
    pub const fn signature_bytes(self) -> usize {
        match self {
            Self::MlDsa65 => bittensor_crypto::mldsa::SIGNATURE_BYTES,
            Self::SlhDsaShake128s => slhdsa::SIGNATURE_BYTES,
            Self::MlDsa44 => bittensor_crypto::mldsa::ml44::SIGNATURE_BYTES,
        }
    }

    /// Returns the exact fixed-size binding domain byte slice for native account binding.
    #[must_use]
    pub const fn binding_domain(self) -> &'static [u8] {
        match self {
            Self::MlDsa65 => ML_DSA_65_BINDING_DOMAIN,
            Self::SlhDsaShake128s => SLH_BINDING_DOMAIN,
            Self::MlDsa44 => ML_DSA_44_BINDING_DOMAIN,
        }
    }
}

/// Explicit `pallet-pq-keys::KeyAlg` enum with exact Subtensor `v607` SCALE indices and
/// non-colliding [`KeyAlg::protocol_byte`] tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KeyAlg {
    /// Rolling NIST P-384 commitment (SCALE `0`, protocol byte `0`).
    P384Rolling,
    /// ML-DSA-65 commitment (SCALE `1`, protocol byte `1`).
    MlDsa65,
    /// `SLH-DSA-SHAKE-128s` commitment (SCALE `2`, protocol byte `2`).
    SlhDsaShake128s,
    /// ML-DSA-44 commitment (SCALE `3`, protocol byte `5`).
    MlDsa44,
}

impl KeyAlg {
    /// Parses a SCALE discriminant byte (`0..=3`).
    #[must_use]
    pub const fn parse_scale_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::P384Rolling),
            1 => Some(Self::MlDsa65),
            2 => Some(Self::SlhDsaShake128s),
            3 => Some(Self::MlDsa44),
            _ => None,
        }
    }

    /// Parses a non-colliding protocol byte (`0`, `1`, `2`, or `5`).
    #[must_use]
    pub const fn parse_protocol_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::P384Rolling),
            1 => Some(Self::MlDsa65),
            2 => Some(Self::SlhDsaShake128s),
            PQ_SCHEME_ML_DSA_44 => Some(Self::MlDsa44),
            _ => None,
        }
    }

    /// Converts a [`PqScheme`] to its corresponding [`KeyAlg`].
    #[must_use]
    pub const fn from_pq_scheme(scheme: PqScheme) -> Self {
        match scheme {
            PqScheme::MlDsa65 => Self::MlDsa65,
            PqScheme::SlhDsaShake128s => Self::SlhDsaShake128s,
            PqScheme::MlDsa44 => Self::MlDsa44,
        }
    }

    /// Returns the SCALE discriminant byte (`0..=3`).
    #[must_use]
    pub const fn scale_index(self) -> u8 {
        match self {
            Self::P384Rolling => 0,
            Self::MlDsa65 => 1,
            Self::SlhDsaShake128s => 2,
            Self::MlDsa44 => 3,
        }
    }

    /// Returns the non-colliding protocol byte shared by commitments, `P384RollingTransition`,
    /// and ZK journals (`MlDsa44` maps to `5`, avoiding V1 rotating tags `3` and `4`).
    #[must_use]
    pub const fn protocol_byte(self) -> u8 {
        match self {
            Self::P384Rolling => 0,
            Self::MlDsa65 => 1,
            Self::SlhDsaShake128s => 2,
            Self::MlDsa44 => PQ_SCHEME_ML_DSA_44,
        }
    }

    /// Returns the canonical ASCII label used in H160 commitment binding statements.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::P384Rolling => "p384-rolling",
            Self::MlDsa65 => "ml-dsa-65",
            Self::SlhDsaShake128s => "slh-dsa-shake-128s",
            Self::MlDsa44 => "ml-dsa-44",
        }
    }

    /// Maps PQ algorithms to their [`PqScheme`], returning `None` for [`KeyAlg::P384Rolling`].
    #[must_use]
    pub const fn pq_scheme(self) -> Option<PqScheme> {
        match self {
            Self::P384Rolling => None,
            Self::MlDsa65 => Some(PqScheme::MlDsa65),
            Self::SlhDsaShake128s => Some(PqScheme::SlhDsaShake128s),
            Self::MlDsa44 => Some(PqScheme::MlDsa44),
        }
    }
}

/// An algorithm-tagged `pallet-pq-keys::KeyCommitment` (`alg` + 32-byte `BLAKE2b-256` hash).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyCommitment {
    /// Committed algorithm tag.
    pub alg: KeyAlg,
    /// `BLAKE2b-256("bittensor/pq-keys/commitment/v1" || [alg.protocol_byte()] || public_key)`.
    pub hash: [u8; HASH32_BYTES],
}

impl KeyCommitment {
    /// Returns whether this commitment is supported by `pallet-pq-keys::supported_commitment`
    /// (nonzero hash and `P384Rolling` or `MlDsa65`).
    #[must_use]
    pub fn is_supported(&self) -> bool {
        self.hash != [0_u8; HASH32_BYTES]
            && matches!(self.alg, KeyAlg::P384Rolling | KeyAlg::MlDsa65)
    }
}

/// Computes `pallet-pq-keys::key_commitment(alg, public_key)` without allocation.
// laws: unverified -- hashes variable-length public key via BLAKE2b-256
#[must_use]
pub fn key_commitment(alg: KeyAlg, public_key: &[u8]) -> KeyCommitment {
    let mut hasher = Blake2b::<HASH32_BYTES>::EMPTY;
    hasher.update(KEY_COMMITMENT_DOMAIN);
    hasher.update(&[alg.protocol_byte()]);
    hasher.update(public_key);
    let mut hash = [0_u8; HASH32_BYTES];
    hasher.finalize(&mut hash);
    KeyCommitment { alg, hash }
}

/// Derives the 32-byte FIPS 204 ML-DSA-65 seed `xi` from a 32-byte Substrate mini-secret
/// (`BLAKE2b-256(mini_secret || b"bittensor/ml-dsa-65")`).
// laws: unverified -- hashes secret seed via BLAKE2b-256
pub fn derive_ml_dsa_65_seed(
    mini_secret: &[u8; HASH32_BYTES],
    output_seed: &mut [u8; HASH32_BYTES],
) {
    let mut hasher = Zeroizing::new(Blake2b::<HASH32_BYTES>::EMPTY);
    hasher.update(mini_secret);
    hasher.update(ML_DSA_65_DERIVATION_DOMAIN);
    hasher.finalize(output_seed);
}

/// Derives the 32-byte FIPS 204 ML-DSA-44 seed `xi` from a 32-byte Substrate mini-secret
/// (`BLAKE2b-256(mini_secret || b"bittensor/ml-dsa-44")`).
// laws: unverified -- hashes secret seed via BLAKE2b-256
pub fn derive_ml_dsa_44_seed(
    mini_secret: &[u8; HASH32_BYTES],
    output_seed: &mut [u8; HASH32_BYTES],
) {
    let mut hasher = Zeroizing::new(Blake2b::<HASH32_BYTES>::EMPTY);
    hasher.update(mini_secret);
    hasher.update(ML_DSA_44_DERIVATION_DOMAIN);
    hasher.finalize(output_seed);
}

/// Derives the 48-byte FIPS 205 `SLH-DSA-SHAKE-128s` seed (`SK.seed || SK.prf || PK.seed`) from a
/// 32-byte Substrate mini-secret (`SHAKE256(b"bittensor/slh-dsa-shake-128s/v1" || mini_secret)`).
// laws: unverified -- hashes secret seed via SHAKE256
pub fn derive_slh_dsa_shake_128s_seed(
    mini_secret: &[u8; HASH32_BYTES],
    output_seed: &mut [u8; slhdsa::SEED_BYTES],
) {
    let mut xof = Zeroizing::new(Shake256::EMPTY);
    xof.update(SLH_DSA_DERIVATION_DOMAIN);
    xof.update(mini_secret);
    let mut reader = Zeroizing::new(xof.reader());
    reader.squeeze(output_seed);
}

/// Derives the deterministic P-384 rolling private key at `index` from `seed`, matching
/// `pallet-pq-keys::derive_p384_scalar` bit-for-bit (`BLAKE2b-512` counter loop reduced mod `n`).
///
/// Returns `true` on success (`output` filled) or `false` if all `2^32` counters reduced to zero.
// laws: unverified -- loops counter with BLAKE2b-512 and P-384 scalar reduction
#[must_use]
pub fn derive_p384_scalar(seed: &[u8], index: u32, output: &mut p384::PrivateKey) -> bool {
    let index_bytes = index.to_le_bytes();
    let mut digest = Zeroizing::new([0_u8; BLAKE2B_512_BYTES]);
    let mut scalar_bytes = Zeroizing::new([0_u8; p384::PRIVATE_KEY_BYTES]);
    let mut counter: u32 = 0;
    // Bound: terminates on the first counter whose 48-byte prefix reduces nonzero mod `n`
    // (failure probability `2^-384` per counter; bounded above by `u32::MAX`).
    loop {
        let mut hasher = Zeroizing::new(Blake2b::<BLAKE2B_512_BYTES>::EMPTY);
        hasher.update(seed);
        hasher.update(P384_DERIVATION_DOMAIN);
        hasher.update(&index_bytes);
        hasher.update(&counter.to_le_bytes());
        hasher.finalize(&mut digest);
        if let Some((first_48, _)) = digest.split_first_chunk::<{ p384::PRIVATE_KEY_BYTES }>()
            && p384::reduce_nonzero_scalar(first_48, &mut scalar_bytes)
        {
            output.fill(&scalar_bytes);
            return true;
        }
        let Some(next) = counter.checked_add(1) else { return false };
        counter = next;
    }
}

/// Writes the native account PQ binding payload `(genesis, account, scheme.binding_domain())` into
/// `output`, returning the exact byte count (`81` for ML-DSA-65, `91` for ML-DSA-44, `100` for
/// `SLH-DSA-SHAKE-128s`).
// laws: unverified -- copies byte slices into caller buffer
pub fn bind_pq_payload(
    scheme: PqScheme,
    genesis: &[u8; HASH32_BYTES],
    account: &[u8; HASH32_BYTES],
    output: &mut [u8],
) -> Result<usize, BufferError> {
    let domain = scheme.binding_domain();
    let required = (2 * HASH32_BYTES).wrapping_add(domain.len());
    if output.len() < required {
        return Err(BufferError::BufferTooShort { required });
    }
    let mut cursor: usize = 0;
    push_bytes(genesis, &mut cursor, output);
    push_bytes(account, &mut cursor, output);
    push_bytes(domain, &mut cursor, output);
    Ok(cursor)
}

/// Builds the exact 74-byte PQ signing payload for H160 binding:
/// `SCALE((genesis, address, H160_BIND_DOMAIN))`.
#[must_use]
pub fn h160_bind_pq_payload(
    genesis: &[u8; HASH32_BYTES],
    address: &[u8; H160_BYTES],
) -> [u8; H160_BIND_PQ_PAYLOAD_BYTES] {
    let mut output = [0_u8; H160_BIND_PQ_PAYLOAD_BYTES];
    let mut cursor: usize = 0;
    push_bytes(genesis, &mut cursor, &mut output);
    push_bytes(address, &mut cursor, &mut output);
    push_bytes(H160_BIND_DOMAIN, &mut cursor, &mut output);
    output
}

/// Appends raw `bytes` into `output` starting at `*cursor`.
fn push_bytes(bytes: &[u8], cursor: &mut usize, output: &mut [u8]) {
    let end = cursor.wrapping_add(bytes.len());
    if let Some(slot) = output.get_mut(*cursor..end) {
        // reason: `slot` was sliced to `bytes.len()`, so both sides have identical length.
        for (target, &source) in slot.iter_mut().zip(bytes.iter()) {
            *target = source;
        }
    }
    *cursor = end;
}

/// Appends lowercase hex encoding of `bytes` into `output` starting at `*cursor`.
fn push_hex_lower(bytes: &[u8], cursor: &mut usize, output: &mut [u8]) {
    for &byte in bytes {
        let high = HEX_LOWER.get(usize::from(byte >> 4_u32)).copied().unwrap_or(b'0');
        let low = HEX_LOWER.get(usize::from(byte & 0x0F)).copied().unwrap_or(b'0');
        push_bytes(&[high, low], cursor, output);
    }
}

/// Writes the exact 243-byte EIP-191 `personal_sign` statement matching
/// `pallet-pq-keys::h160_bind_message`.
// laws: unverified -- hashes public key and formats ASCII hex into fixed buffer
pub fn h160_bind_message(
    genesis: &[u8; HASH32_BYTES],
    address: &[u8; H160_BYTES],
    public_key: &[u8],
    output: &mut [u8; H160_BIND_MESSAGE_BYTES],
) {
    let mut key_hash = [0_u8; HASH32_BYTES];
    bittensor_crypto::hash::blake2_256_public(public_key, &mut key_hash);
    let mut cursor: usize = 0;
    push_bytes(H160_BIND_DOMAIN, &mut cursor, output);
    push_bytes(b"\ngenesis: 0x", &mut cursor, output);
    push_hex_lower(genesis, &mut cursor, output);
    push_bytes(b"\naddress: 0x", &mut cursor, output);
    push_hex_lower(address, &mut cursor, output);
    push_bytes(b"\nscheme: ml-dsa-65\npq_key: 0x", &mut cursor, output);
    push_hex_lower(&key_hash, &mut cursor, output);
}

/// Writes the exact EIP-191 `personal_sign` statement matching
/// `pallet-pq-keys::h160_commitment_bind_message`, returning the written length (`255..=264`).
// laws: unverified -- formats ASCII hex into caller buffer
pub fn h160_commitment_bind_message(
    genesis: &[u8; HASH32_BYTES],
    address: &[u8; H160_BYTES],
    commitment: &KeyCommitment,
    output: &mut [u8],
) -> Result<usize, BufferError> {
    let label = commitment.alg.label().as_bytes();
    let required = H160_COMMITMENT_FIXED_BYTES.wrapping_add(label.len());
    if output.len() < required {
        return Err(BufferError::BufferTooShort { required });
    }
    let mut cursor: usize = 0;
    push_bytes(H160_COMMITMENT_BIND_DOMAIN, &mut cursor, output);
    push_bytes(b"\ngenesis: 0x", &mut cursor, output);
    push_hex_lower(genesis, &mut cursor, output);
    push_bytes(b"\naddress: 0x", &mut cursor, output);
    push_hex_lower(address, &mut cursor, output);
    push_bytes(b"\nalg: ", &mut cursor, output);
    push_bytes(label, &mut cursor, output);
    push_bytes(b"\ncommitment: 0x", &mut cursor, output);
    push_hex_lower(&commitment.hash, &mut cursor, output);
    Ok(cursor)
}

/// Returns the exact byte length of the `v607` migrated transaction signing payload
/// `(MIGRATED_TX_DOMAIN, account, call, extension, implicit)`.
#[must_use]
pub const fn migrated_payload_len(payload: &Payload<'_>) -> Option<usize> {
    let Some(base) = MIGRATED_TX_DOMAIN.len().checked_add(HASH32_BYTES) else { return None };
    let Some(with_call) = base.checked_add(payload.call.len()) else { return None };
    let Some(with_ext) = with_call.checked_add(payload.extension.len()) else { return None };
    with_ext.checked_add(payload.implicit.len())
}

/// Writes the exact `v607` migrated transaction signing payload
/// `(MIGRATED_TX_DOMAIN, account, call, extension, implicit)` into `output`.
// laws: unverified -- copies payload slices into caller buffer
pub fn write_migrated_payload(
    account: &[u8; HASH32_BYTES],
    payload: &Payload<'_>,
    output: &mut [u8],
) -> Result<usize, BufferError> {
    let required = migrated_payload_len(payload).ok_or(BufferError::LengthOverflow)?;
    if output.len() < required {
        return Err(BufferError::BufferTooShort { required });
    }
    let mut cursor: usize = 0;
    push_bytes(MIGRATED_TX_DOMAIN, &mut cursor, output);
    push_bytes(account, &mut cursor, output);
    push_bytes(payload.call, &mut cursor, output);
    push_bytes(payload.extension, &mut cursor, output);
    push_bytes(payload.implicit, &mut cursor, output);
    Ok(cursor)
}
