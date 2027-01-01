//! FIPS 204 ML-DSA-44 (Category 2) signatures sharing the `mldsa` field, NTT, `t1`/`t0`, and
//! `ExpandA`/`SampleInBall` core.
//!
//! All operations are `no_std`, allocation-free, panic-free, and take caller-owned scratch
//! buffers (`KeygenScratch` = 5,120 B, `VerifyScratch` = 6,144 B, `SignScratch` = 6,144 B).

use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::hash::keccak::Shake256;
use crate::mldsa::poly::Poly;
use crate::mldsa::{self, ContextError, KeyDecodeError, SignError, field};
use crate::wipe;

mod codec;
mod ops;
mod sample;
#[cfg(test)]
mod tests;
pub(crate) mod verify;

/// Bytes of a key generation seed `xi`.
pub const SEED_BYTES: usize = mldsa::SEED_BYTES;

/// Bytes of per-signature hedging randomness `rnd` (use `[0; 32]` for deterministic signing).
pub const RND_BYTES: usize = mldsa::RND_BYTES;

/// Bytes of an encoded ML-DSA-44 public key (`rho || t1`).
pub const PUBLIC_KEY_BYTES: usize = 1_312;

/// Bytes of an encoded ML-DSA-44 secret key (`rho || K || tr || s1 || s2 || t0`).
pub const SECRET_KEY_BYTES: usize = 2_560;

/// Bytes of an encoded ML-DSA-44 signature (`c_tilde || z || h`).
pub const SIGNATURE_BYTES: usize = 2_420;

/// Bytes of the message representative `mu`.
pub const MU_BYTES: usize = mldsa::MU_BYTES;

/// Bytes of the public key digest `tr = SHAKE256(pk, 64)`.
pub const TR_BYTES: usize = mldsa::TR_BYTES;

/// Maximum length in bytes of a FIPS 204 pure-mode context string.
pub const MAX_CONTEXT_BYTES: usize = mldsa::MAX_CONTEXT_BYTES;

const _: () = assert!(
    PUBLIC_KEY_BYTES == 32 + codec::K * field::T1_POLY_BYTES
        && SECRET_KEY_BYTES
            == 32
                + 32
                + TR_BYTES
                + (codec::RANK_L + codec::K) * codec::ETA_POLY_BYTES
                + codec::K * field::T0_POLY_BYTES
        && SIGNATURE_BYTES
            == codec::C_TILDE_BYTES + codec::RANK_L * codec::Z_POLY_BYTES + codec::HINT_BYTES,
    "ML-DSA-44 encoded sizes match FIPS 204 Table 2"
);

/// Caller-owned working memory for ML-DSA-44 key generation: `5,120` bytes (`5 KiB`).
///
/// Holds secret polynomials during key generation, is wiped before returning and on drop, is
/// neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct KeygenScratch {
    /// Transformed secret vector `s1_hat`.
    s1_hat: [Poly; codec::RANK_L],
    /// Current row accumulator `t[row]`.
    row: Poly,
}

const _: () = assert!(
    size_of::<KeygenScratch>() == 5 * size_of::<Poly>()
        && size_of::<KeygenScratch>() == 5_120
        && align_of::<KeygenScratch>() == align_of::<i32>(),
    "ML-DSA-44 KeygenScratch is 5 polynomials (5,120 bytes) with no padding"
);

impl KeygenScratch {
    /// An empty zeroed scratch workspace.
    pub const EMPTY: Self = Self { s1_hat: [Poly::ZERO; codec::RANK_L], row: Poly::ZERO };

    /// Borrows both working areas disjointly.
    pub(crate) const fn parts_mut(&mut self) -> (&mut [Poly; codec::RANK_L], &mut Poly) {
        (&mut self.s1_hat, &mut self.row)
    }
}

impl Zeroize for KeygenScratch {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        for poly in &mut self.s1_hat {
            poly.zeroize();
        }
        self.row.zeroize();
    }
}

impl Drop for KeygenScratch {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for KeygenScratch {}

impl fmt::Debug for KeygenScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ml44KeygenScratch(<redacted>)")
    }
}

/// Disjoint mutable borrows of ML-DSA-44 [`SignScratch`]'s three working areas.
pub(crate) struct SignParts<'scratch> {
    /// Commitment vector `w` (later overwritten with `w - c * s2`).
    pub commitment: &'scratch mut [Poly; codec::K],
    /// Transformed challenge polynomial `c_hat`.
    pub c_hat: &'scratch mut Poly,
    /// Temporary working polynomial.
    pub work: &'scratch mut Poly,
}

/// Disjoint mutable borrows of ML-DSA-44 [`VerifyScratch`]'s three working areas.
pub(crate) struct VerifyParts<'scratch> {
    /// Transformed response vector `z_hat`.
    pub z_hat: &'scratch mut [Poly; codec::RANK_L],
    /// Transformed challenge polynomial `c_hat`.
    pub c_hat: &'scratch mut Poly,
    /// Row accumulator polynomial.
    pub row: &'scratch mut Poly,
}

/// Caller-owned working memory for ML-DSA-44 signing: `6,144` bytes (`6 KiB`).
///
/// Holds secret intermediate polynomials during signing, is wiped before returning and on drop,
/// is neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct SignScratch {
    /// Commitment vector `w` (later overwritten in place with `w - c * s2`).
    commitment: [Poly; codec::K],
    /// Transformed challenge polynomial `c_hat`.
    c_hat: Poly,
    /// Temporary polynomial for `y[col]`, `c * s1[col]`, `c * s2[row]`, and `c * t0[row]`.
    work: Poly,
}

const _: () = assert!(
    size_of::<SignScratch>() == 6 * size_of::<Poly>()
        && size_of::<SignScratch>() == 6_144
        && align_of::<SignScratch>() == align_of::<i32>(),
    "ML-DSA-44 SignScratch is 6 polynomials (6,144 bytes) with no padding"
);

impl SignScratch {
    /// An empty zeroed scratch workspace.
    pub const EMPTY: Self =
        Self { commitment: [Poly::ZERO; codec::K], c_hat: Poly::ZERO, work: Poly::ZERO };

    /// Borrows all three working areas disjointly.
    pub(crate) const fn parts_mut(&mut self) -> SignParts<'_> {
        SignParts { commitment: &mut self.commitment, c_hat: &mut self.c_hat, work: &mut self.work }
    }
}

impl Zeroize for SignScratch {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        for poly in &mut self.commitment {
            poly.zeroize();
        }
        self.c_hat.zeroize();
        self.work.zeroize();
    }
}

impl Drop for SignScratch {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SignScratch {}

impl fmt::Debug for SignScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ml44SignScratch(<redacted>)")
    }
}

/// Caller-owned working memory for ML-DSA-44 verification: `6,144` bytes (`6 KiB`).
///
/// Operates exclusively on public inputs.
#[repr(C)]
pub struct VerifyScratch {
    /// Transformed response vector `z_hat`.
    z_hat: [Poly; codec::RANK_L],
    /// Transformed challenge polynomial `c_hat`.
    c_hat: Poly,
    /// Current row accumulator `A[row] * z_hat - c_hat * (t1[row] * 2^d)_hat`, then `w'_Approx`.
    row: Poly,
}

const _: () = assert!(
    size_of::<VerifyScratch>() == 6 * size_of::<Poly>()
        && size_of::<VerifyScratch>() == 6_144
        && align_of::<VerifyScratch>() == align_of::<i32>(),
    "ML-DSA-44 VerifyScratch is 6 polynomials (6,144 bytes) with no padding"
);

impl VerifyScratch {
    /// An empty zeroed verification scratch workspace.
    pub const EMPTY: Self =
        Self { z_hat: [Poly::ZERO; codec::RANK_L], c_hat: Poly::ZERO, row: Poly::ZERO };

    /// Borrows all three working areas disjointly.
    pub(crate) const fn parts_mut(&mut self) -> VerifyParts<'_> {
        VerifyParts { z_hat: &mut self.z_hat, c_hat: &mut self.c_hat, row: &mut self.row }
    }
}

impl Zeroize for VerifyScratch {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        for poly in &mut self.z_hat {
            poly.zeroize();
        }
        self.c_hat.zeroize();
        self.row.zeroize();
    }
}

impl fmt::Debug for VerifyScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ml44VerifyScratch(..)")
    }
}

/// An encoded FIPS 204 ML-DSA-44 public (verifying) key.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VerifyingKey {
    /// The 1,312-byte FIPS 204 encoding `rho || t1`.
    bytes: [u8; PUBLIC_KEY_BYTES],
}

const _: () = assert!(
    size_of::<VerifyingKey>() == PUBLIC_KEY_BYTES && align_of::<VerifyingKey>() == 1,
    "ML-DSA-44 VerifyingKey has the exact layout of its 1,312-byte encoding"
);

impl VerifyingKey {
    /// The all-zero verifying key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; PUBLIC_KEY_BYTES] };

    /// Borrows the 1,312-byte FIPS 204 encoding.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
        &self.bytes
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Computes `tr = SHAKE256(pk, 64)` into `output`.
    pub fn tr(&self, output: &mut [u8; TR_BYTES]) {
        compute_tr(&self.bytes, output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Verifies pure-mode `signature` over `context` and `message` under this key with Subtensor
    /// consensus bounded rejection sampling.
    #[must_use]
    pub fn verify(
        &self,
        context: &[u8],
        message: &[u8],
        signature: &[u8; SIGNATURE_BYTES],
        scratch: &mut VerifyScratch,
    ) -> bool {
        verify::with_context(&self.bytes, context, message, signature, scratch)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Verifies `signature` over precomputed message representative `mu` under this key with
    /// Subtensor consensus bounded rejection sampling.
    #[must_use]
    pub fn verify_mu(
        &self,
        mu: &[u8; MU_BYTES],
        signature: &[u8; SIGNATURE_BYTES],
        scratch: &mut VerifyScratch,
    ) -> bool {
        verify::from_mu(&self.bytes, mu, signature, scratch)
    }

    /// Copies `bytes` into this verifying key in place.
    pub const fn fill(&mut self, bytes: &[u8; PUBLIC_KEY_BYTES]) {
        self.bytes = *bytes;
    }
}

impl fmt::Debug for VerifyingKey {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ml44VerifyingKey(..)")
    }
}

/// A validated FIPS 204 ML-DSA-44 secret (signing) key.
///
/// The key bytes are wiped on drop. The type is neither `Clone` nor `PartialEq`, and its `Debug`
/// output holds no key material.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct SigningKey {
    /// The 2,560-byte FIPS 204 encoding `rho || K || tr || s1 || s2 || t0`.
    bytes: [u8; SECRET_KEY_BYTES],
}

const _: () = assert!(
    size_of::<SigningKey>() == SECRET_KEY_BYTES && align_of::<SigningKey>() == 1,
    "ML-DSA-44 SigningKey has the exact layout of its 2,560-byte encoding"
);

impl SigningKey {
    /// The all-zero signing key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; SECRET_KEY_BYTES] };

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Derives a key pair from `seed` directly into `output_public` and `output_secret`.
    pub fn generate_into(
        seed: &[u8; SEED_BYTES],
        scratch: &mut KeygenScratch,
        output_public: &mut VerifyingKey,
        output_secret: &mut Self,
    ) {
        Self::generate_into_bytes(seed, scratch, &mut output_public.bytes, output_secret);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Derives a key pair from `seed` directly into raw public-key bytes `output_public` and
    /// `output_secret`.
    pub fn generate_into_bytes(
        seed: &[u8; SEED_BYTES],
        scratch: &mut KeygenScratch,
        output_public: &mut [u8; PUBLIC_KEY_BYTES],
        output_secret: &mut Self,
    ) {
        ops::keygen_from_seed(seed, scratch, output_public, &mut output_secret.bytes);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Validates `bytes` and copies them into `output`, wiping `output` on error.
    pub fn decode_into(
        bytes: &[u8; SECRET_KEY_BYTES],
        output: &mut Self,
    ) -> Result<(), KeyDecodeError> {
        if !ops::validate_secret_key_bytes(bytes) {
            output.zeroize();
            return Err(KeyDecodeError::InvalidSecretCoefficient);
        }
        output.bytes = *bytes;
        Ok(())
    }

    /// Exposes the raw 2,560-byte FIPS 204 secret key encoding.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; SECRET_KEY_BYTES] {
        &self.bytes
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Copies the embedded 64-byte public key hash `tr` into `output`.
    pub fn tr(&self, output: &mut [u8; TR_BYTES]) {
        ops::copy_secret_tr(&self.bytes, output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Produces a pure-mode signature over `context` and `message` using randomness `rnd`.
    pub fn sign_with_context(
        &self,
        context: &[u8],
        message: &[u8],
        rnd: &[u8; RND_BYTES],
        scratch: &mut SignScratch,
        output_signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        ops::sign_with_context(&self.bytes, context, message, rnd, scratch, output_signature)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Produces a deterministic (`rnd = [0; 32]`) pure-mode signature over `context` and `message`.
    pub fn sign_deterministic(
        &self,
        context: &[u8],
        message: &[u8],
        scratch: &mut SignScratch,
        output_signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        ops::sign_deterministic(&self.bytes, context, message, scratch, output_signature)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Signs a precomputed 64-byte message representative `mu` with randomness `rnd`.
    pub fn sign_mu(
        &self,
        mu: &[u8; MU_BYTES],
        rnd: &[u8; RND_BYTES],
        scratch: &mut SignScratch,
        output_signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        ops::sign_for_mu(&self.bytes, mu, rnd, scratch, output_signature)
    }
}

impl Zeroize for SigningKey {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for SigningKey {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SigningKey {}

impl fmt::Debug for SigningKey {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ml44SigningKey(<redacted>)")
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Derives an ML-DSA-44 public/secret key pair from a 32-byte seed `xi` (FIPS 204 Algorithm 6)
/// in `5,120` bytes of scratch, wiping `scratch` and dead stack frames before returning.
pub fn keygen_from_seed(
    seed: &[u8; SEED_BYTES],
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; SECRET_KEY_BYTES],
) {
    ops::keygen_from_seed(seed, scratch, output_public, output_secret);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Computes the 64-byte public key digest `tr = SHAKE256(public_key, 64)`.
pub fn compute_tr(public_key: &[u8; PUBLIC_KEY_BYTES], output: &mut [u8; TR_BYTES]) {
    let mut xof = Shake256::EMPTY;
    xof.update_public(public_key);
    let mut reader = xof.reader_public();
    reader.squeeze_public(output);
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Computes the FIPS 204 pure-mode message representative `mu`.
pub fn compute_mu(
    tr: &[u8; TR_BYTES],
    context: &[u8],
    message: &[u8],
    output: &mut [u8; MU_BYTES],
) -> Result<(), ContextError> {
    mldsa::compute_mu(tr, context, message, output)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Signs `message` under FIPS 204 pure-mode `context` with caller-supplied randomness `rnd`.
pub fn sign_with_context(
    secret_key: &[u8; SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    rnd: &[u8; RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    ops::sign_with_context(secret_key, context, message, rnd, scratch, output_signature)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Signs `message` deterministically (`rnd = [0; 32]`) under FIPS 204 pure-mode `context`.
pub fn sign_deterministic(
    secret_key: &[u8; SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    ops::sign_deterministic(secret_key, context, message, scratch, output_signature)
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Signs a precomputed 64-byte message representative `mu` with randomness `rnd`.
pub fn sign_mu(
    secret_key: &[u8; SECRET_KEY_BYTES],
    mu: &[u8; MU_BYTES],
    rnd: &[u8; RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    ops::sign_for_mu(secret_key, mu, rnd, scratch, output_signature)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies a FIPS 204 pure-mode `signature` over `context` and `message` under `public_key` with
/// Subtensor consensus bounded rejection sampling.
#[must_use]
pub fn verify(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    verify::with_context(public_key, context, message, signature, scratch)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies `signature` over a caller-computed 64-byte message representative `mu` under
/// `public_key` with Subtensor consensus bounded rejection sampling.
#[must_use]
pub fn verify_mu(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    mu: &[u8; MU_BYTES],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    verify::from_mu(public_key, mu, signature, scratch)
}
