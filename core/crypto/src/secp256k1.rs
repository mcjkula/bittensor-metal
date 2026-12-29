//! secp256k1: its scalars, points and SEC1 encodings, ECDSA signing with RFC 6979 nonces, and
//! public-key recovery.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::secp256k1::ecdsa::{SignError, Signature};
use crate::secp256k1::group::Point;
use crate::secp256k1::scalar::{PrivateKeyError, Scalar};
use crate::wipe;

mod comb_table;
pub mod ecdsa;
mod field;
pub mod group;
mod rfc6979;
pub mod scalar;

/// Bytes of a private key.
pub const PRIVATE_KEY_BYTES: usize = 32;

/// A secret private key: 32 big-endian bytes of a scalar.
///
/// The bytes are wiped on drop, and a key is built and copied in its place, never moved out of
/// it. The type is neither `Clone` nor `PartialEq`, and its `Debug` output holds no byte of it.
/// It has the layout of its bytes, so a key a caller keeps and wipes can be borrowed in place.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct PrivateKey {
    /// The secret bytes.
    bytes: [u8; PRIVATE_KEY_BYTES],
}

const _: () = assert!(
    size_of::<PrivateKey>() == PRIVATE_KEY_BYTES && align_of::<PrivateKey>() == 1,
    "a private key is its bytes, so a caller's may be lent in place"
);

impl PrivateKey {
    /// The zero key, to be overwritten in its place.
    pub const ZERO: Self = Self { bytes: [0; PRIVATE_KEY_BYTES] };

    /// Exposes the key to the one operation that needs its bytes.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; PRIVATE_KEY_BYTES] {
        &self.bytes
    }

    /// Copies `bytes` into this key, in place. The caller wipes its own copy.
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
        f.write_str("PrivateKey(<redacted>)")
    }
}

// laws: unverified -- derived Debug formats inner unverified Signature field
/// A signature and the compressed public key of its signer, derived once.
#[derive(Debug)]
pub struct SigningOutput {
    /// The signature.
    pub signature: Signature,
    /// The compressed SEC1 public key.
    pub public_key: [u8; group::COMPRESSED_BYTES],
}

/// Signs `message_hash` with `private_key`, with any recovery id up to 3.
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn sign(
    private_key: &PrivateKey,
    message_hash: &[u8; ecdsa::MESSAGE_HASH_BYTES],
) -> Result<Signature, SignError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut scalar = Scalar::zero();
    private_scalar_into(private_key, &mut scalar)?;
    ecdsa::sign(&scalar, message_hash, ecdsa::MAX_RECOVERY_ID)
}

/// Signs `message_hash` with `private_key`, with any recovery id up to 3, and returns the
/// compressed public key the signing derived.
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn sign_with_public_key(
    private_key: &PrivateKey,
    message_hash: &[u8; ecdsa::MESSAGE_HASH_BYTES],
) -> Result<SigningOutput, SignError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut scalar = Scalar::zero();
    private_scalar_into(private_key, &mut scalar)?;
    let public_point = Zeroizing::new(Point::mul_generator_affine(&scalar));
    let signature = ecdsa::sign(&scalar, message_hash, ecdsa::MAX_RECOVERY_ID)?;
    Ok(SigningOutput { signature, public_key: public_point.to_compressed() })
}

/// Returns the compressed SEC1 public key of `private_key`.
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn public_key(
    private_key: &PrivateKey,
) -> Result<[u8; group::COMPRESSED_BYTES], PrivateKeyError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut scalar = Scalar::zero();
    Scalar::decode_private_key_into(&private_key.bytes, &mut scalar)?;
    let public_point = Zeroizing::new(Point::mul_generator_affine(&scalar));
    Ok(public_point.to_compressed())
}

/// Writes the scalar of `private_key` into `output`.
// reason: barrier so that no word of the key stays in a callee-saved register of the
// caller across its next call: inlined, on Cortex-M33 the decode left key words in r5, r6 and r9
// to r11 across the call of `ecdsa::sign`.
#[inline(never)]
fn private_scalar_into(private_key: &PrivateKey, output: &mut Scalar) -> Result<(), SignError> {
    Scalar::decode_private_key_into(&private_key.bytes, output)
        .map_err(|PrivateKeyError::InvalidPrivateKey| SignError::InvalidPrivateKey)
}
