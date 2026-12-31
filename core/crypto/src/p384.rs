//! NIST P-384 (`secp384r1`) ECDSA with RFC 6979 HMAC-SHA-384 nonces, canonical low-S
//! signatures, and 49-byte compressed SEC1 public keys.
//!
//! All operations are `no_std`, allocation-free, panic-free, and constant-time on secret keys and
//! nonces.

use core::error::Error;
use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::hash::{self, sha2};
use crate::p384::point::Point;
use crate::p384::rfc6979::Generator;
use crate::p384::scalar::Scalar;
use crate::wipe::{self, SecretBytes};

mod field;
mod limb;
mod point;
mod rfc6979;
mod scalar;
#[cfg(test)]
mod tests;

/// Bytes of a P-384 private key scalar (`48`).
pub const PRIVATE_KEY_BYTES: usize = limb::ENCODED_BYTES;

/// Bytes of a compressed SEC1 P-384 public key (`49`: `0x02`/`0x03` || 48-byte big-endian `x`).
pub const PUBLIC_KEY_BYTES: usize = point::COMPRESSED_BYTES;

/// Bytes of a canonical low-S P-384 ECDSA signature (`96`: 48-byte `r` || 48-byte `s`).
pub const SIGNATURE_BYTES: usize = 2 * limb::ENCODED_BYTES;

/// Bytes of a SHA-384 prehash digest (`48`).
pub const PREHASH_BYTES: usize = sha2::SHA384_DIGEST_BYTES;

/// Words of dead stack cleared below key derivation and signing (`1,408 * 4 = 5,632` bytes).
const SIGNING_STACK_WORDS: usize = 1_408;

/// A secret 48-byte P-384 private key scalar (big-endian), wiped on drop.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct PrivateKey {
    /// Big-endian scalar bytes in `[1, n - 1]`.
    bytes: [u8; PRIVATE_KEY_BYTES],
}

const _: () = assert!(
    size_of::<PrivateKey>() == PRIVATE_KEY_BYTES && align_of::<PrivateKey>() == 1,
    "P-384 PrivateKey has the exact layout of its 48-byte scalar encoding"
);

impl PrivateKey {
    /// The zero key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; PRIVATE_KEY_BYTES] };

    /// Exposes the raw 48-byte big-endian private scalar bytes.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; PRIVATE_KEY_BYTES] {
        &self.bytes
    }

    /// Copies `bytes` into this key in place.
    pub const fn fill(&mut self, bytes: &[u8; PRIVATE_KEY_BYTES]) {
        self.bytes = *bytes;
    }
}

impl Zeroize for PrivateKey {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for PrivateKey {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for PrivateKey {}

impl fmt::Debug for PrivateKey {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("P384PrivateKey(<redacted>)")
    }
}

/// Reason a P-384 private key was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivateKeyError {
    /// Private scalar is zero or not below the P-384 group order `n`.
    InvalidPrivateKey,
}

impl fmt::Display for PrivateKeyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidPrivateKey => {
                f.write_str("P-384 private key is zero or not below the group order")
            }
        }
    }
}

impl Error for PrivateKeyError {}

/// Reduces an arbitrary 48-byte big-endian integer modulo the P-384 group order `n`, writing the
/// canonical 48-byte big-endian result to `output` and returning `true` iff the result is nonzero.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[must_use]
pub fn reduce_nonzero_scalar(
    input: &[u8; PRIVATE_KEY_BYTES],
    output: &mut [u8; PRIVATE_KEY_BYTES],
) -> bool {
    let _timing_guard = DataIndependentTiming::enable();
    let reduced = Scalar::reduce_48(input);
    if reduced.is_zero() {
        wipe::bytes(output);
        return false;
    }
    reduced.encode_into(output);
    true
}

/// Returns whether `public_key` is a valid 49-byte compressed SEC1 P-384 curve point.
// laws: unverified -- iterates or splits byte slices via core::slice
#[must_use]
pub fn validate_public_key(public_key: &[u8; PUBLIC_KEY_BYTES]) -> bool {
    Point::decode_compressed(public_key).is_some()
}

/// Derives the 49-byte compressed SEC1 public key of `private_key` in constant time.
// reason: timing barrier keeping secret arithmetic from moving past DIT restoration.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn public_key_derive(
    private_key: &PrivateKey,
) -> Result<[u8; PUBLIC_KEY_BYTES], PrivateKeyError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut secret = Scalar::ZERO;
    if !Scalar::decode_nonzero_into(&private_key.bytes, &mut secret) {
        return Err(PrivateKeyError::InvalidPrivateKey);
    }
    let point = Zeroizing::new(Point::mul_generator_ct(&secret));
    let compressed = point.encode_compressed().ok_or(PrivateKeyError::InvalidPrivateKey);
    bittensor_timing::wipe_stack::<SIGNING_STACK_WORDS>();
    compressed
}

/// Signs a 48-byte SHA-384 `prehash` deterministically (RFC 6979 HMAC-SHA-384) with `private_key`,
/// producing a canonical low-S 96-byte `(r || s)` signature.
// reason: timing barrier keeping secret arithmetic from moving past DIT restoration.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn sign_prehash(
    private_key: &PrivateKey,
    prehash: &[u8; PREHASH_BYTES],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), PrivateKeyError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut secret = Scalar::ZERO;
    if !Scalar::decode_nonzero_into(&private_key.bytes, &mut secret) {
        wipe::bytes(output_signature);
        return Err(PrivateKeyError::InvalidPrivateKey);
    }
    let message = Scalar::reduce_48(prehash);
    sign_with_scalar(&secret, &message, output_signature);
    bittensor_timing::wipe_stack::<SIGNING_STACK_WORDS>();
    Ok(())
}

/// Hashes `message` with SHA-384 and signs the digest deterministically with `private_key`.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
pub fn sign_message(
    private_key: &PrivateKey,
    message: &[u8],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), PrivateKeyError> {
    let mut digest = [0_u8; PREHASH_BYTES];
    hash::sha2_384(message, &mut digest);
    sign_prehash(private_key, &digest, output_signature)
}

/// Runs the RFC 6979 signing loop for a validated `secret` scalar and reduced `message` scalar.
fn sign_with_scalar(
    secret: &Scalar,
    message: &Scalar,
    output_signature: &mut [u8; SIGNATURE_BYTES],
) {
    let mut nonces = Generator::ZERO;
    nonces.init(secret, message);
    let mut nonce = Scalar::ZERO;
    // Bound: RFC 6979 advances until a nonce produces nonzero `r` and nonzero `s`.
    loop {
        nonces.next_into(&mut nonce);
        let point = Zeroizing::new(Point::mul_generator_ct(&nonce));
        let Some((x_affine, _)) = point.affine() else {
            nonces.reject();
            continue;
        };
        let mut x_bytes = Zeroizing::new(SecretBytes::<PRIVATE_KEY_BYTES>::ZERO);
        x_bytes.init_in_place(|slot| *slot = x_affine.encode());
        let r_scalar = Scalar::reduce_48(x_bytes.expose_secret());
        if r_scalar.is_zero() {
            nonces.reject();
            continue;
        }
        let k_inv = nonce.invert();
        let s_raw = k_inv.mul(&message.add(&r_scalar.mul(secret)));
        if s_raw.is_zero() {
            nonces.reject();
            continue;
        }
        let s_low = s_raw.to_low_s();
        if let Some((out_r, rest)) = output_signature.split_first_chunk_mut::<PRIVATE_KEY_BYTES>()
            && let Some(out_s) = rest.first_chunk_mut::<PRIVATE_KEY_BYTES>()
        {
            r_scalar.encode_into(out_r);
            s_low.encode_into(out_s);
        }
        return;
    }
}

/// Verifies a canonical low-S 96-byte `(r || s)` P-384 ECDSA signature over a 48-byte `prehash`
/// under a 49-byte compressed SEC1 `public_key`.
///
/// Rejects malformed or off-curve public keys, `r == 0`, `r >= n`, `s == 0`, `s > (n - 1) / 2`,
/// and invalid equations.
// laws: unverified -- iterates or splits byte slices via core::slice
#[must_use]
pub fn verify_prehash(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    prehash: &[u8; PREHASH_BYTES],
    signature: &[u8; SIGNATURE_BYTES],
) -> bool {
    let Some((r_bytes, rest)) = signature.split_first_chunk::<PRIVATE_KEY_BYTES>() else {
        return false;
    };
    let Some(s_bytes) = rest.first_chunk::<PRIVATE_KEY_BYTES>() else { return false };
    let Some(r_scalar) = Scalar::decode_strict(r_bytes) else { return false };
    let Some(s_scalar) = Scalar::decode_strict(s_bytes) else { return false };
    if r_scalar.is_zero() || s_scalar.is_zero() || s_scalar.is_high() {
        return false;
    }
    let Some(public_point) = Point::decode_compressed(public_key) else { return false };
    let message = Scalar::reduce_48(prehash);
    let s_inv = s_scalar.invert();
    let u1 = message.mul(&s_inv);
    let u2 = r_scalar.mul(&s_inv);
    let point = Point::mul_double_public(&u1, &u2, &public_point);
    let Some((x_affine, _)) = point.affine() else { return false };
    let computed_r = Scalar::reduce_48(&x_affine.encode());
    computed_r.ct_eq(&r_scalar)
}

/// Hashes `message` with SHA-384 and verifies a canonical low-S P-384 signature.
// laws: unverified -- iterates or splits byte slices via core::slice
#[must_use]
pub fn verify_message(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    message: &[u8],
    signature: &[u8; SIGNATURE_BYTES],
) -> bool {
    let mut digest = [0_u8; PREHASH_BYTES];
    hash::sha2_384_public(message, &mut digest);
    verify_prehash(public_key, &digest, signature)
}
