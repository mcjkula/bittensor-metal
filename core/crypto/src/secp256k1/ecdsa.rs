//! ECDSA over secp256k1 with RFC 6979 nonces, low-S signatures, and public-key recovery.

use core::fmt;

use timing::DataIndependentTiming;
use zeroize::Zeroizing;

use crate::cast;
use crate::secp256k1::field;
use crate::secp256k1::group::{self, Affine, CompressedDecodeError, Point};
use crate::secp256k1::rfc6979::{Generator, NonceError};
use crate::secp256k1::scalar::{self, Scalar};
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
/// [`timing::wipe_stack`] clears after a signature.
const SIGNING_STACK_WORDS: usize = 414;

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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidPrivateKey => {
                f.write_str("private key is zero or not below the group order")
            }
        }
    }
}

impl core::error::Error for SignError {}

/// Reasons a signature recovers no public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoverError {
    /// The signature names no public key.
    InvalidSignature,
}

impl fmt::Display for RecoverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidSignature => f.write_str("signature recovers no public key"),
        }
    }
}

impl core::error::Error for RecoverError {}

/// Signs `message_hash` with `private_key`, retrying nonces until the recovery id is at most
/// `max_recovery_id`: 1 for a wire that carries only the parity of y, else
/// [`MAX_RECOVERY_ID`].
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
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
    timing::wipe_stack::<SIGNING_STACK_WORDS>();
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
    let r_scalar = Scalar::reduce(x_bytes.expose_secret());
    let x_reduced = scalar::is_at_least_order(x_bytes.expose_secret());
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
    let s_scalar = s_raw.low_s();
    let negated = u8::from(!s_scalar.equivalent(&s_raw));
    let recovery_id = ((x_reduced << 1_u32) | parity) ^ negated;
    if recovery_id > max_recovery_id {
        return None;
    }
    Some(Signature { r_scalar, s_scalar, recovery_id })
}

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
    let public_key = Zeroizing::new(Point::mul_double_scalar_public(
        &message_term,
        &signature_term,
        &nonce_point,
    ));
    public_key.to_affine().ok_or(RecoverError::InvalidSignature)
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
    }
}
