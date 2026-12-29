//! ECDSA over secp256k1 with RFC 6979 nonces, low-S signatures, and public-key recovery.

use core::error::Error;
use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroizing;

use crate::cast;
use crate::secp256k1::group::{self, Affine, CompressedDecodeError, Point};
use crate::secp256k1::rfc6979::{Generator, NonceError};
use crate::secp256k1::scalar::{self, DecodeError, PrivateKeyError, Scalar};
use crate::secp256k1::{self, PrivateKey, field};
use crate::wipe::SecretBytes;

/// The largest recovery id: bit 1 says x exceeded n, bit 0 is the parity of y.
pub const MAX_RECOVERY_ID: u8 = 3;

/// Bytes of a message hash.
pub const MESSAGE_HASH_BYTES: usize = 32;

/// Bytes of an encoded recoverable signature: r, s and the recovery id.
pub const SIGNATURE_BYTES: usize = 2 * scalar::ENCODED_BYTES + 1;

/// Bits of a scalar limb.
const LIMB_BITS: u32 = u64::BITS;

/// Bytes of a scalar limb.
const LIMB_BYTES: usize = size_of::<u64>();

/// Words of stack below [`sign`]'s frame that its nonce search reaches on the Cortex-M33, which
/// [`bittensor_timing::wipe_stack`] clears after a signature.
const SIGNING_STACK_WORDS: usize = 414;

// laws: unverified -- derived Debug formats inner unverified Scalar fields
/// A recoverable signature: r, the low-S s, and the recovery id.
#[derive(Debug)]
pub struct Signature {
    /// r, the x coordinate of the nonce point modulo n; never zero.
    pub r_scalar: Scalar,
    /// s, at most n / 2; never zero.
    pub s_scalar: Scalar,
    /// The recovery id, at most the bound the signer passed.
    pub recovery_id: u8,
}

impl Signature {
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// The 65 bytes of the signature: big-endian r, big-endian s, then the recovery id.
    #[must_use]
    pub fn encode(&self) -> [u8; SIGNATURE_BYTES] {
        let r_bytes = self.r_scalar.encode();
        let s_bytes = self.s_scalar.encode();
        let recovery_id = [self.recovery_id];
        let mut bytes = [0_u8; SIGNATURE_BYTES];
        let parts = r_bytes.iter().chain(&s_bytes).chain(&recovery_id);
        // reason: r, s and the recovery id are the 32, 32 and 1 bytes of the encoding.
        for (slot, byte) in bytes.iter_mut().zip(parts) {
            *slot = *byte;
        }
        bytes
    }
}

/// Reasons a private key makes no signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// The private key is zero, or not below the group order.
    InvalidPrivateKey,
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidPrivateKey => {
                f.write_str("private key is zero or not below the group order")
            }
        }
    }
}

impl Error for SignError {}

/// Reasons a signature recovers no public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoverError {
    /// The signature names no public key.
    InvalidSignature,
}

impl fmt::Display for RecoverError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidSignature => f.write_str("signature recovers no public key"),
        }
    }
}

impl Error for RecoverError {}

/// Reasons [`verify`] cannot judge a signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The public key is not a valid compressed secp256k1 point.
    InvalidPublicKey(CompressedDecodeError),
    /// r or s is zero, or the recovery id exceeds [`MAX_RECOVERY_ID`].
    InvalidSignature,
    /// r or s is not below the group order, or s exceeds half the group order.
    NonCanonical,
}

impl From<CompressedDecodeError> for VerifyError {
    fn from(source: CompressedDecodeError) -> Self {
        Self::InvalidPublicKey(source)
    }
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidPublicKey(_) => "ECDSA public key is not a valid compressed curve point",
            Self::InvalidSignature => {
                "ECDSA signature scalar is zero or recovery id is out of range"
            }
            Self::NonCanonical => "ECDSA signature scalar is non-canonical or high-S",
        })
    }
}

impl Error for VerifyError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPublicKey(source) => Some(source),
            Self::InvalidSignature | Self::NonCanonical => None,
        }
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Returns the compressed SEC1 public key of `private_key`.
pub fn public_key_derive(
    private_key: &PrivateKey,
) -> Result<[u8; group::COMPRESSED_BYTES], PrivateKeyError> {
    secp256k1::public_key(private_key)
}

/// Signs `message_hash` with `private_key`, retrying nonces until the recovery id is at most
/// `max_recovery_id`: 1 for a wire that carries only the parity of y, else
/// [`MAX_RECOVERY_ID`].
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn sign(
    private_key: &Scalar,
    message_hash: &[u8; MESSAGE_HASH_BYTES],
    max_recovery_id: u8,
) -> Result<Signature, SignError> {
    let _timing_guard = DataIndependentTiming::enable();
    let message = Scalar::reduce(message_hash);
    let signature = nonce_signature(private_key, &message, max_recovery_id)?;
    // The products of the nonce inverse and m + r d leave their words in the dead frames of the
    // scalar arithmetic.
    bittensor_timing::wipe_stack::<SIGNING_STACK_WORDS>();
    Ok(signature)
}

/// Signs `message` with the first RFC 6979 nonce whose signature is accepted.
fn nonce_signature(
    private_key: &Scalar,
    message: &Scalar,
    max_recovery_id: u8,
) -> Result<Signature, SignError> {
    // The generator is wiped where it lies when the function returns; it is never moved.
    let mut nonces = Generator::ZERO;
    nonces
        .init(private_key, message)
        .map_err(|NonceError::InvalidPrivateKey| SignError::InvalidPrivateKey)?;
    let mut nonce = Scalar::zero();
    // Bound: RFC 6979 advances until a nonce produces a valid signature within `max_recovery_id`.
    loop {
        nonces.next_into(&mut nonce);
        if let Some(signature) = attempt(private_key, message, &nonce, max_recovery_id) {
            return Ok(signature);
        }
        nonces.reject();
    }
}

/// The signature of the nonce `nonce`, or `None` when r or s is zero or the recovery id
/// exceeds `max_recovery_id`, which reject the nonce.
fn attempt(
    private_key: &Scalar,
    message: &Scalar,
    nonce: &Scalar,
    max_recovery_id: u8,
) -> Option<Signature> {
    let affine = Zeroizing::new(Point::mul_generator_affine(nonce));
    let mut x_bytes = Zeroizing::new(SecretBytes::<{ field::ENCODED_BYTES }>::ZERO);
    x_bytes.init_in_place(|slot| *slot = field::encode(affine.x_coordinate()));
    let (r_scalar, x_reduced) = Scalar::reduce_with_carry(x_bytes.expose_secret());
    if r_scalar.is_zero() {
        return None;
    }
    let parity = u8::from(field::is_odd(affine.y_coordinate()));
    let nonce_inverse = nonce.inverse();
    let private_term = r_scalar.mul(private_key);
    let sum = message.add(&private_term);
    let s_raw = nonce_inverse.mul(&sum);
    if s_raw.is_zero() {
        return None;
    }
    let (s_scalar, negated) = s_raw.low_s_with_flag();
    let recovery_id = ((x_reduced << 1_u32) | parity) ^ negated;
    if recovery_id > max_recovery_id {
        return None;
    }
    Some(Signature { r_scalar, s_scalar, recovery_id })
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Returns the public key whose signature of `message_hash` is `r_scalar`, `s_scalar` and
/// `recovery_id`.
pub fn recover(
    message_hash: &[u8; MESSAGE_HASH_BYTES],
    r_scalar: &Scalar,
    s_scalar: &Scalar,
    recovery_id: u8,
) -> Result<Affine, RecoverError> {
    if recovery_id > MAX_RECOVERY_ID || r_scalar.is_zero() || s_scalar.is_zero() {
        return Err(RecoverError::InvalidSignature);
    }
    let compressed =
        nonce_point_encoding(r_scalar, recovery_id).ok_or(RecoverError::InvalidSignature)?;
    let nonce_point = Point::decode_compressed(&compressed).map_err(|failure| match failure {
        CompressedDecodeError::InvalidPrefix
        | CompressedDecodeError::MissingSquareRoot
        | CompressedDecodeError::NonCanonical => RecoverError::InvalidSignature,
    })?;
    let message = Scalar::reduce(message_hash);
    let r_inverse = r_scalar.inverse();
    let negated = message.negate();
    let message_term = negated.mul(&r_inverse);
    let signature_term = s_scalar.mul(&r_inverse);
    let public_key = Point::mul_double_scalar_public(&message_term, &signature_term, &nonce_point);
    public_key.to_affine().ok_or(RecoverError::InvalidSignature)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Returns whether the 65-byte low-S recoverable `signature` (`r || s || recovery_id`) signs
/// `message_hash` under the 33-byte compressed `public_key`.
///
/// Rejects invalid public keys, zero scalars, non-canonical or high-S scalars, and recovery ids
/// above [`MAX_RECOVERY_ID`] with [`VerifyError`]; returns `Ok(false)` for well-formed inputs
/// that do not satisfy the verification equation or carry a mismatched recovery id.
pub fn verify(
    signature: &[u8; SIGNATURE_BYTES],
    public_key: &[u8; group::COMPRESSED_BYTES],
    message_hash: &[u8; MESSAGE_HASH_BYTES],
) -> Result<bool, VerifyError> {
    let [scalars @ .., recovery_id] = *signature;
    if recovery_id > MAX_RECOVERY_ID {
        return Err(VerifyError::InvalidSignature);
    }
    let (halves, _) = scalars.as_chunks::<{ scalar::ENCODED_BYTES }>();
    let [r_bytes, s_bytes] = halves else { return Err(VerifyError::InvalidSignature) };
    let r_scalar =
        Scalar::decode(r_bytes).map_err(|DecodeError::NonCanonical| VerifyError::NonCanonical)?;
    let s_scalar =
        Scalar::decode(s_bytes).map_err(|DecodeError::NonCanonical| VerifyError::NonCanonical)?;
    if r_scalar.is_zero() || s_scalar.is_zero() {
        return Err(VerifyError::InvalidSignature);
    }
    if !s_scalar.is_low_s() {
        return Err(VerifyError::NonCanonical);
    }
    let public_point = Point::decode_compressed(public_key)?;
    let message = Scalar::reduce(message_hash);
    let s_inverse = s_scalar.inverse();
    let message_term = message.mul(&s_inverse);
    let r_term = r_scalar.mul(&s_inverse);
    let point = Point::mul_double_scalar_public(&message_term, &r_term, &public_point);
    let Some(affine) = point.to_affine() else { return Ok(false) };
    let x_bytes = field::encode(affine.x_coordinate());
    let (computed_r, x_reduced) = Scalar::reduce_with_carry(&x_bytes);
    let parity = u8::from(field::is_odd(affine.y_coordinate()));
    let expected_recovery_id = (x_reduced << 1_u32) | parity;
    Ok(computed_r.equivalent(&r_scalar) && recovery_id == expected_recovery_id)
}

/// The compressed encoding of the nonce point that `r_scalar` and `recovery_id` name: x is r,
/// plus n when bit 1 of the id is set, and the prefix carries bit 0. `None` when x exceeds
/// 2^256; [`Point::decode_compressed`] rejects an x of p or more.
fn nonce_point_encoding(
    r_scalar: &Scalar,
    recovery_id: u8,
) -> Option<[u8; group::COMPRESSED_BYTES]> {
    let addend =
        if (recovery_id >> 1_u32) != 0 { scalar::MODULUS } else { [0; scalar::LIMB_COUNT] };
    let mut words = [0_u64; scalar::LIMB_COUNT];
    let mut carry: u128 = 0;
    // reason: the three arrays hold four limbs each. Two limbs and a carry of 0 or 1 fit 65
    // bits.
    for (slot, (limb, add)) in words.iter_mut().zip(r_scalar.limbs().iter().zip(&addend)) {
        let sum = u128::from(*limb).wrapping_add(u128::from(*add)).wrapping_add(carry);
        *slot = cast::truncate_u128_to_u64(sum);
        carry = sum >> LIMB_BITS;
    }
    if carry != 0 {
        return None;
    }
    let mut compressed = [0_u8; group::COMPRESSED_BYTES];
    let [prefix, x_bytes @ ..] = &mut compressed;
    *prefix = group::EVEN_PREFIX.wrapping_add(recovery_id & 1);
    let (chunks, _) = x_bytes.as_chunks_mut::<LIMB_BYTES>();
    // reason: the four words fill the four big-endian chunks, the lowest word the last.
    for (chunk, word) in chunks.iter_mut().zip(words.iter().rev()) {
        *chunk = word.to_be_bytes();
    }
    Some(compressed)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use vectors::evm;

    use super::*;

    /// The 33-byte compressed key that r = 2 and the message 42 recover.
    const RECOVERED: [u8; 33] = [
        0x03, 0x66, 0xBC, 0x7F, 0x22, 0x0A, 0x05, 0x31, 0xC0, 0x83, 0xD1, 0xF7, 0xC4, 0x6A, 0xFA,
        0xD0, 0x6A, 0xE0, 0xEF, 0x90, 0xEE, 0xC1, 0x89, 0xDA, 0x35, 0x65, 0xF3, 0xC7, 0xAB, 0x5B,
        0xC8, 0x87, 0xC6,
    ];

    /// p - n: an r that, with bit 1 of the recovery id, names x = p.
    const P_LESS_N: [u8; 32] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0x45, 0x51, 0x23, 0x19, 0x50, 0xB7, 0x5F,
        0xC4, 0x40, 0x2D, 0xA1, 0x72, 0x2F, 0xC9, 0xBA, 0xEE,
    ];

    /// The 32 big-endian bytes of `value`.
    fn small(value: u8) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        let [.., last] = &mut bytes;
        *last = value;
        bytes
    }

    #[test]
    fn recovery_carries_the_reduced_x_bit_through_low_s_normalization() {
        let message = small(42);
        let r_scalar = Scalar::decode(&small(2)).unwrap();
        let one = Scalar::one();
        let negated = one.negate();
        for (s_scalar, recovery_id) in [(&one, 2_u8), (&negated, 3)] {
            let recovered = recover(&message, &r_scalar, s_scalar, recovery_id).unwrap();
            assert_eq!(recovered.to_compressed(), RECOVERED);
        }
        let impossible = Scalar::decode(&P_LESS_N).unwrap();
        assert_eq!(
            recover(&message, &impossible, &one, 2).err(),
            Some(RecoverError::InvalidSignature)
        );
    }

    #[test]
    fn recovery_rejects_out_of_range_inputs() {
        let one = Scalar::one();
        let zero = Scalar::zero();
        let message = [7_u8; 32];
        assert_eq!(recover(&message, &one, &one, 4).err(), Some(RecoverError::InvalidSignature));
        assert_eq!(recover(&message, &zero, &one, 0).err(), Some(RecoverError::InvalidSignature));
        assert_eq!(recover(&message, &one, &zero, 0).err(), Some(RecoverError::InvalidSignature));
        let maximum = one.negate();
        assert_eq!(
            recover(&message, &maximum, &one, 2).err(),
            Some(RecoverError::InvalidSignature)
        );
    }

    #[test]
    fn signing_bounds_the_recovery_id_and_recovers_the_signer() {
        let private_key = Scalar::reduce(&[0x42; 32]);
        let public_key = Point::mul_generator_affine(&private_key).to_compressed();
        for index in 0_u8..32 {
            let hash = [index; 32];
            for bound in [1_u8, MAX_RECOVERY_ID] {
                let signature = sign(&private_key, &hash, bound).unwrap();
                assert!(signature.recovery_id <= bound);
                assert!(signature.s_scalar.is_low_s());
                let recovered =
                    recover(&hash, &signature.r_scalar, &signature.s_scalar, signature.recovery_id);
                assert_eq!(recovered.unwrap().to_compressed(), public_key);
            }
        }
        assert_eq!(sign(&Scalar::zero(), &[0; 32], 3).err(), Some(SignError::InvalidPrivateKey));
    }

    #[test]
    fn a_recovery_id_bound_of_zero_keeps_the_recorded_signature_of_key_one_low_s() {
        let row = evm::ECDSA.rows().next().unwrap();
        let hash: [u8; 32] = row.get("message_hash").unwrap().parse_bytes().unwrap();
        let recorded: [u8; SIGNATURE_BYTES] = row.get("signature").unwrap().parse_bytes().unwrap();
        let one = Scalar::one();
        assert_eq!(sign(&one, &hash, 2).unwrap().encode(), recorded);
        let bounded = [
            0x39, 0x95, 0x93, 0xFF, 0xDA, 0xDC, 0xE7, 0x23, 0xE4, 0x30, 0xBE, 0x65, 0x40, 0x6F,
            0x7E, 0xC9, 0x30, 0x44, 0x53, 0x71, 0xAA, 0x8A, 0xB9, 0x51, 0x21, 0x45, 0x87, 0x98,
            0x64, 0x76, 0xB4, 0xA4, 0x71, 0x1D, 0x5A, 0x75, 0xBD, 0x18, 0x79, 0xAB, 0x2F, 0x6C,
            0xA1, 0x38, 0x48, 0xE5, 0xF8, 0x5F, 0xC9, 0x48, 0x2F, 0x12, 0x4B, 0xBB, 0x74, 0x2D,
            0x4B, 0x79, 0xD4, 0x54, 0x2C, 0x70, 0x1F, 0xFD, 0x00,
        ];
        assert_eq!(sign(&one, &hash, 0).unwrap().encode(), bounded);
    }

    #[test]
    fn errors_name_their_reason() {
        assert_eq!(
            alloc::format!("{}", SignError::InvalidPrivateKey),
            "private key is zero or not below the group order"
        );
        assert_eq!(
            alloc::format!("{}", RecoverError::InvalidSignature),
            "signature recovers no public key"
        );
        assert_eq!(
            alloc::format!("{}", VerifyError::InvalidSignature),
            "ECDSA signature scalar is zero or recovery id is out of range"
        );
        assert_eq!(
            alloc::format!("{}", VerifyError::NonCanonical),
            "ECDSA signature scalar is non-canonical or high-S"
        );
        let pubkey_err = VerifyError::from(CompressedDecodeError::InvalidPrefix);
        assert_eq!(
            alloc::format!("{pubkey_err}"),
            "ECDSA public key is not a valid compressed curve point"
        );
        assert!(pubkey_err.source().is_some());
        assert!(VerifyError::InvalidSignature.source().is_none());
        assert!(VerifyError::NonCanonical.source().is_none());
    }

    #[test]
    fn public_key_derive_and_verify_round_trip_across_kat_rows() {
        for row in evm::ECDSA.rows() {
            let key_bytes: [u8; secp256k1::PRIVATE_KEY_BYTES] =
                row.get("private_key").unwrap().parse_bytes().unwrap();
            let hash: [u8; MESSAGE_HASH_BYTES] =
                row.get("message_hash").unwrap().parse_bytes().unwrap();
            let expected_pubkey: [u8; group::COMPRESSED_BYTES] =
                row.get("compressed_public_key").unwrap().parse_bytes().unwrap();
            let expected_sig: [u8; SIGNATURE_BYTES] =
                row.get("signature").unwrap().parse_bytes().unwrap();

            let mut private_key = PrivateKey::ZERO;
            private_key.fill(&key_bytes);
            let derived = public_key_derive(&private_key).unwrap();
            let signed = secp256k1::sign(&private_key, &hash).unwrap().encode();
            drop(private_key);

            assert_eq!(derived, expected_pubkey);
            assert_eq!(signed, expected_sig);
            assert_eq!(verify(&signed, &derived, &hash), Ok(true));
        }

        let mut other_key = PrivateKey::ZERO;
        other_key.fill(&small(99));
        let other_pubkey = public_key_derive(&other_key).unwrap();
        drop(other_key);

        let mut primary_key = PrivateKey::ZERO;
        primary_key.fill(&[0x42; secp256k1::PRIVATE_KEY_BYTES]);
        let primary_pubkey = public_key_derive(&primary_key).unwrap();
        let hash = [0x17; MESSAGE_HASH_BYTES];
        let signed = secp256k1::sign(&primary_key, &hash).unwrap().encode();
        drop(primary_key);

        assert_eq!(verify(&signed, &primary_pubkey, &hash), Ok(true));
        assert_eq!(verify(&signed, &other_pubkey, &hash), Ok(false));

        let mut wrong_hash = hash;
        wrong_hash[0] ^= 1;
        assert_eq!(verify(&signed, &primary_pubkey, &wrong_hash), Ok(false));

        let mut wrong_recovery_id = signed;
        wrong_recovery_id[64] ^= 1;
        assert_eq!(verify(&wrong_recovery_id, &primary_pubkey, &hash), Ok(false));
    }

    #[test]
    fn public_key_derive_rejects_invalid_private_keys() {
        let order: [u8; 32] = [
            0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
            0xFF, 0xFE, 0xBA, 0xAE, 0xDC, 0xE6, 0xAF, 0x48, 0xA0, 0x3B, 0xBF, 0xD2, 0x5E, 0x8C,
            0xD0, 0x36, 0x41, 0x41,
        ];
        for invalid in [[0; 32], order, [0xFF; 32]] {
            let mut key = PrivateKey::ZERO;
            key.fill(&invalid);
            assert_eq!(public_key_derive(&key), Err(PrivateKeyError::InvalidPrivateKey));
        }
    }

    #[test]
    fn verify_rejects_invalid_public_keys_and_non_canonical_or_invalid_signatures() {
        let mut key = PrivateKey::ZERO;
        key.fill(&small(7));
        let pubkey = public_key_derive(&key).unwrap();
        let hash = [0x33; MESSAGE_HASH_BYTES];
        let signed = secp256k1::sign(&key, &hash).unwrap();
        let encoded = signed.encode();
        drop(key);

        // Invalid public keys: bad prefix, x >= p, and off-curve x.
        let mut bad_prefix = pubkey;
        bad_prefix[0] = 0x04;
        assert_eq!(
            verify(&encoded, &bad_prefix, &hash),
            Err(VerifyError::InvalidPublicKey(CompressedDecodeError::InvalidPrefix))
        );
        let mut non_canonical_x = [0xFF_u8; group::COMPRESSED_BYTES];
        non_canonical_x[0] = 0x02;
        assert_eq!(
            verify(&encoded, &non_canonical_x, &hash),
            Err(VerifyError::InvalidPublicKey(CompressedDecodeError::NonCanonical))
        );
        let mut off_curve = [0_u8; group::COMPRESSED_BYTES];
        off_curve[0] = 0x02;
        off_curve[32] = 5;
        assert_eq!(
            verify(&encoded, &off_curve, &hash),
            Err(VerifyError::InvalidPublicKey(CompressedDecodeError::MissingSquareRoot))
        );

        // Invalid recovery id.
        for bad_id in [4_u8, 27, 255] {
            let mut sig = encoded;
            sig[64] = bad_id;
            assert_eq!(verify(&sig, &pubkey, &hash), Err(VerifyError::InvalidSignature));
        }

        // Zero r or zero s.
        let mut zero_r = encoded;
        zero_r[..32].fill(0);
        assert_eq!(verify(&zero_r, &pubkey, &hash), Err(VerifyError::InvalidSignature));
        let mut zero_s = encoded;
        zero_s[32..64].fill(0);
        assert_eq!(verify(&zero_s, &pubkey, &hash), Err(VerifyError::InvalidSignature));

        // Non-canonical r >= n or s >= n.
        let mut non_canonical_r = encoded;
        non_canonical_r[..32].fill(0xFF);
        assert_eq!(verify(&non_canonical_r, &pubkey, &hash), Err(VerifyError::NonCanonical));
        let mut non_canonical_s = encoded;
        non_canonical_s[32..64].fill(0xFF);
        assert_eq!(verify(&non_canonical_s, &pubkey, &hash), Err(VerifyError::NonCanonical));

        // High-S malleable twin `(r, n - s, recovery_id ^ 1)`.
        let mut high_s = encoded;
        let negated_s = signed.s_scalar.negate().encode();
        for (slot, byte) in high_s.iter_mut().skip(32).zip(negated_s) {
            *slot = byte;
        }
        high_s[64] ^= 1;
        assert_eq!(verify(&high_s, &pubkey, &hash), Err(VerifyError::NonCanonical));
    }
}
