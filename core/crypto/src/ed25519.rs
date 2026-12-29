//! Ed25519 signatures over Edwards25519 with SHA-512, and Substrate's hard derivation of seeds.
//!
//! Spec: RFC 8032 section 5.1 for keys and signing. Verification takes the ZIP-215 accept set
//! that Substrate's default verifier takes: non-canonical point encodings are admitted, the
//! response scalar must be canonical, and the cofactored equation decides. Hard derivation is
//! `sp-core`'s `Ed25519HDKD`: the BLAKE2b-256 of the SCALE-encoded label, the seed and the chain
//! code.

use core::error::Error;
use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::curve25519::edwards::Edwards25519;
use crate::curve25519::scalar::CanonicalScalar;
use crate::hash::blake2b::Blake2b;
use crate::hash::sha2::{SHA512_DIGEST_BYTES, Sha512};
use crate::wipe::{self, SecretBytes};

/// Bytes of a seed.
pub const SEED_BYTES: usize = 32;

/// Bytes of an encoded public key.
pub const PUBLIC_KEY_BYTES: usize = 32;

/// Bytes of one half of a signature: the encoded commitment R or the response scalar S.
const HALF_BYTES: usize = 32;

/// Bytes of an encoded signature, `R || S`.
pub const SIGNATURE_BYTES: usize = 2 * HALF_BYTES;

/// Bytes of a chain code.
pub const CHAIN_CODE_BYTES: usize = 32;

/// The SCALE encoding of the hard-derivation label `Ed25519HDKD`: its one-byte compact length 44,
/// then the 11 bytes of the label.
const HDKD_LABEL: &[u8; 12] = b"\x2cEd25519HDKD";

/// Words of stack below [`Seed::public_key`]'s and [`sign_into`]'s frames that their calls reach
/// on the Cortex-M33, which [`bittensor_timing::wipe_stack`] clears before returning.
const PUBLIC_KEY_STACK_WORDS: usize = 316;

/// Mask that clears the sign bit in the top byte of a compressed Edwards25519 encoding.
const SIGN_BIT_CLEAR_MASK: u8 = 0x7F;

/// Canonical encodings of the Edwards25519 8-torsion subgroup (sign bit clear).
///
/// Clearing the sign bit in byte 31 maps all 14 small-order encodings onto these seven rows.
const SMALL_ORDER_ENCODINGS: [[u8; PUBLIC_KEY_BYTES]; 7] = [
    [0x00; PUBLIC_KEY_BYTES],
    [
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ],
    [
        0x26, 0xE8, 0x95, 0x8F, 0xC2, 0xB2, 0x27, 0xB0, 0x45, 0xC3, 0xF4, 0x89, 0xF2, 0xEF, 0x98,
        0xF0, 0xD5, 0xDF, 0xAC, 0x05, 0xD3, 0xC6, 0x33, 0x39, 0xB1, 0x38, 0x02, 0x88, 0x6D, 0x53,
        0xFC, 0x05,
    ],
    [
        0xC7, 0x17, 0x6A, 0x70, 0x3D, 0x4D, 0xD8, 0x4F, 0xBA, 0x3C, 0x0B, 0x76, 0x0D, 0x10, 0x67,
        0x0F, 0x2A, 0x20, 0x53, 0xFA, 0x2C, 0x39, 0xCC, 0xC6, 0x4E, 0xC7, 0xFD, 0x77, 0x92, 0xAC,
        0x03, 0x7A,
    ],
    [
        0xEC, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0x7F,
    ],
    [
        0xED, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0x7F,
    ],
    [
        0xEE, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0x7F,
    ],
];

/// An RFC 8032 compressed Edwards public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PublicKey {
    /// The encoding.
    pub bytes: [u8; PUBLIC_KEY_BYTES],
}

/// An RFC 8032 signature: the encoded commitment R, then the response scalar S.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Signature {
    /// The encoding, `R || S`.
    pub bytes: [u8; SIGNATURE_BYTES],
}

/// A signature and the public key of its signer, derived once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SigningOutput {
    /// The signature.
    pub signature: Signature,
    /// The public key of the seed that signed.
    pub public_key: PublicKey,
}

/// A secret seed of 32 bytes.
///
/// The bytes are wiped on drop, and a seed is built and copied in its place, never moved out of
/// it. The type is neither `Clone` nor `PartialEq`, and its `Debug` output holds no byte of it.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct Seed {
    /// The secret bytes.
    bytes: [u8; SEED_BYTES],
}

const _: () = assert!(
    size_of::<Seed>() == SEED_BYTES && align_of::<Seed>() == 1,
    "a seed is its bytes, so a caller's may be lent in place",
);

impl Seed {
    /// The zero seed, to be overwritten in its place.
    pub const ZERO: Self = Self { bytes: [0; SEED_BYTES] };

    /// Writes to `child` the hard child of the seed bytes `seed` at `chain_code`: the
    /// BLAKE2b-256 of the encoded label `Ed25519HDKD`, the seed and the chain code.
    ///
    /// The seeds are read and written in place so that no copy of either is left behind.
    // reason: barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn derive_hard_into(
        seed: &[u8; SEED_BYTES],
        chain_code: &[u8; CHAIN_CODE_BYTES],
        child: &mut [u8; SEED_BYTES],
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut hash = Blake2b::<SEED_BYTES>::EMPTY;
        hash.update(HDKD_LABEL);
        hash.update(seed);
        hash.update(chain_code);
        hash.finalize(child);
    }

    /// Exposes the seed to the one operation that needs its bytes.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; SEED_BYTES] {
        &self.bytes
    }

    /// Returns the public key of the seed: the base point times the clamped low half of the
    /// SHA-512 of the seed.
    // reason: barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    #[must_use]
    pub fn public_key(&self) -> PublicKey {
        let _timing_guard = DataIndependentTiming::enable();
        // The blocks wipe each secret where it lies, before the stack wipe: `drop` would move it
        // and wipe only the copy.
        let bytes = {
            let mut low = Zeroizing::new(SecretBytes::<HALF_BYTES>::ZERO);
            {
                let mut expanded = Zeroizing::new(SecretBytes::<SHA512_DIGEST_BYTES>::ZERO);
                Sha512::hash(&self.bytes, expanded.expose_secret_mut());
                let (halves, _) = expanded.expose_secret().as_chunks::<HALF_BYTES>();
                let [first, _] = halves else {
                    unreachable!("a SHA-512 digest is two halves of 32 bytes")
                };
                low.init_in_place(|slot| *slot = *first);
            }
            let mut secret_scalar = CanonicalScalar::ZERO;
            CanonicalScalar::from_clamped_into(low.expose_secret_mut(), &mut secret_scalar);
            let point = Zeroizing::new(Edwards25519::mul_base(&secret_scalar));
            point.encode()
        };
        // The scalar reduction leaves words of the scalar, and the wipes of the expanded seed
        // words of the seed, in the dead frames of the calls.
        bittensor_timing::wipe_stack::<PUBLIC_KEY_STACK_WORDS>();
        PublicKey { bytes }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes to `child` the hard child of this seed at `chain_code`, as
    /// [`Seed::derive_hard_into`].
    pub fn derive_hard(&self, chain_code: &[u8; CHAIN_CODE_BYTES], child: &mut Self) {
        Self::derive_hard_into(&self.bytes, chain_code, &mut child.bytes);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Signs the exact bytes of `message`.
    pub fn sign(&self, message: &[u8]) -> Result<Signature, SignError> {
        let mut signature = Signature { bytes: [0; SIGNATURE_BYTES] };
        let mut public_key = PublicKey { bytes: [0; HALF_BYTES] };
        sign_into(self, message, &mut signature, &mut public_key)?;
        Ok(signature)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Signs the exact bytes of `message` and returns the public key the signing derived.
    pub fn sign_with_public_key(&self, message: &[u8]) -> Result<SigningOutput, SignError> {
        let mut output = SigningOutput {
            signature: Signature { bytes: [0; SIGNATURE_BYTES] },
            public_key: PublicKey { bytes: [0; HALF_BYTES] },
        };
        sign_into(self, message, &mut output.signature, &mut output.public_key)?;
        Ok(output)
    }

    /// Copies `bytes` into this seed, in place. The caller wipes its own copy.
    pub const fn fill(&mut self, bytes: &[u8; SEED_BYTES]) {
        self.bytes = *bytes;
    }

    /// Copies `source` into this seed, in place.
    pub const fn assign(&mut self, source: &Self) {
        self.bytes = source.bytes;
    }

    /// Exposes the seed for writing to the one operation that derives it in place.
    pub(crate) const fn expose_secret_mut(&mut self) -> &mut [u8; SEED_BYTES] {
        &mut self.bytes
    }
}

impl Zeroize for Seed {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for Seed {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Seed {}

impl fmt::Debug for Seed {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Seed(<redacted>)")
    }
}

/// Reasons a seed makes no signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// The commitment of the deterministic nonce has x = 0.
    UnexpectedIdentity,
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnexpectedIdentity => f.write_str("Ed25519 nonce commitment has x equal to zero"),
        }
    }
}

impl Error for SignError {}

/// Reasons a signature or a public key is not well formed for verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// R is no point of the curve.
    InvalidCommitment,
    /// The public key is no point of the curve.
    InvalidPublicKey,
    /// S is not below the group order.
    NonCanonical,
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidCommitment => "Ed25519 signature commitment is not a curve point",
            Self::InvalidPublicKey => "Ed25519 public key is not a curve point",
            Self::NonCanonical => "Ed25519 signature scalar is not below the group order",
        })
    }
}

impl Error for VerifyError {}

/// Returns whether `bytes` is one of the 14 small-order Ed25519 encodings: the seven canonical
/// 8-torsion encodings and their sign-bit twins (`bytes[31] |= 0x80`).
#[must_use]
pub fn is_small_order_encoding(bytes: &[u8; PUBLIC_KEY_BYTES]) -> bool {
    let mut canonical = *bytes;
    let [.., last] = &mut canonical;
    *last &= SIGN_BIT_CLEAR_MASK;
    let [enc0, enc1, enc2, enc3, enc4, enc5, enc6] = SMALL_ORDER_ENCODINGS;
    let low_torsion = canonical == enc0 || canonical == enc1 || canonical == enc2;
    let mid_torsion = canonical == enc3 || canonical == enc4 || canonical == enc5;
    low_torsion || mid_torsion || canonical == enc6
}

/// Hashes `R || A || message` with public SHA-512 and reduces the wide digest into `challenge`.
// reason: keeps the 216-byte `Sha512` state, 64-byte digest, and compression frame off
// `verify`'s stack while `mul_double_base_vartime` runs on Cortex-M33.
#[inline(never)]
fn hash_challenge_public(
    commitment: &[u8; HALF_BYTES],
    public_key: &[u8; PUBLIC_KEY_BYTES],
    message: &[u8],
    challenge: &mut CanonicalScalar,
) {
    let mut hash = Sha512::EMPTY;
    hash.update_public(commitment);
    hash.update_public(public_key);
    hash.update_public(message);
    let mut challenge_wide = [0_u8; SHA512_DIGEST_BYTES];
    hash.finalize_public(&mut challenge_wide);
    CanonicalScalar::from_wide_bytes_into(&challenge_wide, challenge);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Returns whether `signature` signs `message` under `public_key`, by the cofactored equation
/// `[8](S B - k A - R) = 0` with k the reduced SHA-512 of `R || A || message`.
pub fn verify(
    signature: &Signature,
    public_key: &PublicKey,
    message: &[u8],
) -> Result<bool, VerifyError> {
    let (commitment, response) = halves(&signature.bytes);
    let mut response_scalar = CanonicalScalar::ZERO;
    if !CanonicalScalar::decode_into(&response, &mut response_scalar) {
        return Err(VerifyError::NonCanonical);
    }
    let negated =
        Edwards25519::decode(&public_key.bytes).ok_or(VerifyError::InvalidPublicKey)?.neg();
    let expected = Edwards25519::decode(&commitment).ok_or(VerifyError::InvalidCommitment)?;
    let mut challenge = CanonicalScalar::ZERO;
    hash_challenge_public(&commitment, &public_key.bytes, message, &mut challenge);
    let combination = Edwards25519::mul_double_base_vartime(&response_scalar, &negated, &challenge)
        .sub(&expected)
        .clear_cofactor();
    Ok(combination.is_identity())
}

/// Signs `message` with `seed` and writes the signature and derived public key, wiping dead child
/// frames on both success and early failure.
// reason: barrier so that no secret arithmetic of the caller moves past
// the restoring of the timing mode.
#[inline(never)]
fn sign_into(
    seed: &Seed,
    message: &[u8],
    signature: &mut Signature,
    public_key: &mut PublicKey,
) -> Result<(), SignError> {
    let _timing_guard = DataIndependentTiming::enable();
    let signed = sign_steps(seed, message, signature, public_key);
    bittensor_timing::wipe_stack::<PUBLIC_KEY_STACK_WORDS>();
    signed
}

/// Core signing steps of [`sign_into`] inside data-independent timing mode; all secret locals
/// drop before [`sign_into`] wipes the stack below its frame.
fn sign_steps(
    seed: &Seed,
    message: &[u8],
    signature: &mut Signature,
    public_key: &mut PublicKey,
) -> Result<(), SignError> {
    // Each secret is wiped where it lies on scope exit: `drop` would move it and wipe only the
    // copy.
    let mut secret_scalar = CanonicalScalar::ZERO;
    let mut nonce = CanonicalScalar::ZERO;
    {
        let mut digest = Zeroizing::new(SecretBytes::<SHA512_DIGEST_BYTES>::ZERO);
        Sha512::hash(&seed.bytes, digest.expose_secret_mut());
        // The halves are used in place in the digest: the low half becomes the secret scalar, and
        // the high half, the nonce prefix, is hashed before the digest is reused.
        let (halves, _) = digest.expose_secret_mut().as_chunks_mut::<HALF_BYTES>();
        let [low, prefix] = halves else {
            unreachable!("a SHA-512 digest is two halves of 32 bytes")
        };
        CanonicalScalar::from_clamped_into(low, &mut secret_scalar);
        {
            let mut hash = Sha512::EMPTY;
            hash.update(prefix);
            hash.update(message);
            hash.finalize(digest.expose_secret_mut());
        }
        CanonicalScalar::from_wide_bytes_into(digest.expose_secret(), &mut nonce);
    }
    let commitment = {
        let public_point = Zeroizing::new(Edwards25519::mul_base(&secret_scalar));
        let mut commitment_point = Zeroizing::new(Edwards25519::IDENTITY);
        if !Edwards25519::mul_base_checked(&nonce, &mut commitment_point) {
            return Err(SignError::UnexpectedIdentity);
        }
        // Encode both points with one shared field inversion via Montgomery's batch trick.
        let (public_bytes, commitment) =
            Edwards25519::encode_pair_in_timing(&public_point, &commitment_point);
        *public_key = PublicKey { bytes: public_bytes };
        commitment
    };
    let mut challenge = CanonicalScalar::ZERO;
    {
        let mut digest = Zeroizing::new(SecretBytes::<SHA512_DIGEST_BYTES>::ZERO);
        let mut hash = Sha512::EMPTY;
        hash.update(&commitment);
        hash.update(&public_key.bytes);
        hash.update(message);
        hash.finalize(digest.expose_secret_mut());
        CanonicalScalar::from_wide_bytes_into(digest.expose_secret(), &mut challenge);
    }
    let mut response = CanonicalScalar::ZERO;
    CanonicalScalar::mul_add_reduced_into(
        challenge.expose_secret(),
        secret_scalar.expose_secret(),
        nonce.expose_secret(),
        &mut response,
    );
    *signature = Signature { bytes: joined(&commitment, response.expose_secret()) };
    Ok(())
}

/// The two halves of an encoded signature: R and S.
fn halves(bytes: &[u8; SIGNATURE_BYTES]) -> ([u8; HALF_BYTES], [u8; HALF_BYTES]) {
    let mut first = [0_u8; HALF_BYTES];
    let mut second = [0_u8; HALF_BYTES];
    let (chunks, _) = bytes.as_chunks::<HALF_BYTES>();
    // reason: a signature is two chunks of 32 bytes.
    for (slot, chunk) in [&mut first, &mut second].into_iter().zip(chunks) {
        *slot = *chunk;
    }
    (first, second)
}

/// The signature encoding of `commitment` then `response`.
fn joined(commitment: &[u8; HALF_BYTES], response: &[u8; HALF_BYTES]) -> [u8; SIGNATURE_BYTES] {
    let mut bytes = [0_u8; SIGNATURE_BYTES];
    let (chunks, _) = bytes.as_chunks_mut::<HALF_BYTES>();
    // reason: a signature is two chunks of 32 bytes.
    for (chunk, half) in chunks.iter_mut().zip([commitment, response]) {
        *chunk = *half;
    }
    bytes
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use core::str;

    use super::*;

    fn seed_of(fill: u8) -> Seed {
        let mut seed = Seed::ZERO;
        seed.fill(&[fill; SEED_BYTES]);
        seed
    }

    fn hex<const N: usize>(text: &str) -> [u8; N] {
        let mut bytes = [0_u8; N];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        assert_eq!(pairs.len(), N);
        // reason: the length of the text is asserted to be two digits per byte.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    #[test]
    fn zeroize_clears_every_byte_of_a_seed() {
        let mut seed = seed_of(0x5A);
        seed.zeroize();
        assert_eq!(seed.expose_secret(), &[0; SEED_BYTES]);
    }

    #[test]
    fn the_debug_output_of_a_seed_holds_no_byte() {
        assert_eq!(format!("{:?}", seed_of(0x5A)), "Seed(<redacted>)");
    }

    #[test]
    fn a_non_canonical_response_scalar_is_an_error() {
        let seed = seed_of(1);
        let mut signature = seed.sign(b"hello").unwrap();
        let public_key = seed.public_key();
        drop(seed);
        let [.., last] = &mut signature.bytes;
        *last = 0xFF;
        assert_eq!(verify(&signature, &public_key, b"hello"), Err(VerifyError::NonCanonical));
    }

    #[test]
    fn points_off_the_curve_are_errors_in_their_order() {
        let seed = seed_of(1);
        let signature = seed.sign(b"hello").unwrap();
        let public_key = seed.public_key();
        drop(seed);
        let off_curve = [2_u8; 32];
        assert!(Edwards25519::decode(&off_curve).is_none());
        assert_eq!(
            verify(&signature, &PublicKey { bytes: off_curve }, b"hello"),
            Err(VerifyError::InvalidPublicKey)
        );
        let (_, response) = halves(&signature.bytes);
        let no_commitment = Signature { bytes: joined(&off_curve, &response) };
        assert_eq!(
            verify(&no_commitment, &public_key, b"hello"),
            Err(VerifyError::InvalidCommitment)
        );
        assert_eq!(
            verify(&no_commitment, &PublicKey { bytes: off_curve }, b"hello"),
            Err(VerifyError::InvalidPublicKey)
        );
    }

    #[test]
    fn verification_follows_substrate_zip_215_semantics() {
        let mut encodings = [[0_u8; 32]; 8];
        encodings[1][0] = 1;
        encodings[2] = hex("26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05");
        encodings[3] = hex("c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a");
        // reason: the three encodings of y = p, p + 1 and p + 2 fill slots 4 to 6.
        for (encoding, low) in encodings.iter_mut().skip(4).zip([0xEC_u8, 0xED, 0xEE]) {
            *encoding = [0xFF; 32];
            encoding[0] = low;
            encoding[31] = 0x7F;
        }
        encodings[7][0] = 1;
        encodings[7][31] = 0x80;
        for public in encodings {
            for commitment in encodings {
                let signature = Signature { bytes: joined(&commitment, &[0; 32]) };
                let verified = verify(&signature, &PublicKey { bytes: public }, b"Zcash");
                assert_eq!(verified, Ok(true), "{public:02x?} {commitment:02x?}");
            }
        }
    }

    #[test]
    fn a_seed_derives_its_public_key_and_signs() {
        let seed = seed_of(1);
        let public_key = seed.public_key();
        let signature = seed.sign(b"message").unwrap();
        assert_eq!(verify(&signature, &public_key, b"message"), Ok(true));
        let mut child = Seed::ZERO;
        seed.derive_hard(&[3; CHAIN_CODE_BYTES], &mut child);
        assert_ne!(seed.expose_secret(), child.expose_secret());
    }

    #[test]
    fn hard_derivation_hashes_the_label_seed_and_chain_code() {
        let seed = seed_of(1);
        let mut child = Seed::ZERO;
        seed.derive_hard(&[2; CHAIN_CODE_BYTES], &mut child);
        drop(seed);
        let mut expected = [0_u8; 32];
        let mut hash = Blake2b::<32>::EMPTY;
        hash.update(&[44]);
        hash.update(b"Ed25519HDKD");
        hash.update(&[1; 32]);
        hash.update(&[2; 32]);
        hash.finalize(&mut expected);
        assert_eq!(child.expose_secret(), &expected);
    }

    #[test]
    fn combined_signing_returns_the_signature_and_the_public_key() {
        let seed = seed_of(1);
        let output = seed.sign_with_public_key(b"combined signing").unwrap();
        assert_eq!(output.signature, seed.sign(b"combined signing").unwrap());
        assert_eq!(output.public_key, seed.public_key());
    }

    #[test]
    fn rfc_8032_key_pair_and_signature_match_kat() {
        let mut seed = Seed::ZERO;
        seed.fill(&hex("8052030376d47112be7f73ed7a019293dd12ad910b654455798b4667d73de166"));
        let public_key = seed.public_key();
        let signature = seed.sign(b"test").unwrap();
        drop(seed);
        assert_eq!(
            public_key.bytes,
            hex("2d6f7455d97b4a3a10d7293909d1a4f2058cb9a370e43fa8154bb280db839083")
        );
        let expected: [u8; 64] =
            hex("10a442b4a80cc4225b154f43bef28d2472ca80221951262eb8e0df9091575e26\
             87cc486e77263c3418c757522d54f84b0359236abbbd4acd20dc297fdca66808");
        assert_eq!(signature.bytes, expected);
        assert_eq!(verify(&signature, &public_key, b"test"), Ok(true));
        assert_eq!(verify(&signature, &public_key, b"TEST"), Ok(false));
    }

    #[test]
    fn small_order_filter_matches_all_14_encodings() {
        let all_14: [&str; 14] = [
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000080",
            "0100000000000000000000000000000000000000000000000000000000000000",
            "0100000000000000000000000000000000000000000000000000000000000080",
            "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
            "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
            "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
            "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
            "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        ];
        for encoded in all_14 {
            assert!(is_small_order_encoding(&hex(encoded)), "{encoded}");
        }
        assert!(!is_small_order_encoding(&[1_u8; PUBLIC_KEY_BYTES]));
        assert!(!is_small_order_encoding(&hex(
            "2d6f7455d97b4a3a10d7293909d1a4f2058cb9a370e43fa8154bb280db839083"
        )));
    }
}
