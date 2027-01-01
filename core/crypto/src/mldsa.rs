//! FIPS 204 ML-DSA-65 signatures with Subtensor consensus bounded rejection sampling.
//!
//! All operations are `no_std`, allocation-free, panic-free, and take caller-owned scratch
//! buffers (`KeygenScratch` = 6,144 B, `VerifyScratch` = 7,168 B, `SignScratch` = 8,192 B) by
//! streaming `ExpandA` one polynomial at a time. Verification enforces Subtensor's consensus XOF
//! budgets (`<= 894` bytes per `RejNTTPoly` and `<= 221` bytes for `SampleInBall`) and supports
//! caller-streamed `mu` via [`verify_mu`].

use core::error::Error;
use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::hash::keccak::Shake256;
use crate::mldsa::poly::Poly;
use crate::wipe;

mod field;
mod keygen;
pub mod ml44;
pub mod ml87;
mod pack;
mod poly;
mod sample;
mod sign;
#[cfg(test)]
mod tests;
mod verify;

/// Bytes of a key generation seed `xi`.
pub const SEED_BYTES: usize = 32;

/// Bytes of per-signature hedging randomness `rnd` (use `[0; 32]` for deterministic signing).
pub const RND_BYTES: usize = 32;

/// Bytes of an encoded ML-DSA-65 public key (`rho || t1`).
pub const PUBLIC_KEY_BYTES: usize = 1_952;

/// Bytes of an encoded ML-DSA-65 secret key (`rho || K || tr || s1 || s2 || t0`).
pub const SECRET_KEY_BYTES: usize = 4_032;

/// Bytes of an encoded ML-DSA-65 signature (`c_tilde || z || h`).
pub const SIGNATURE_BYTES: usize = 3_309;

/// Bytes of the message representative `mu`.
pub const MU_BYTES: usize = 64;

/// Bytes of the public key digest `tr = SHAKE256(pk, 64)`.
pub const TR_BYTES: usize = 64;

/// Maximum length in bytes of a FIPS 204 pure-mode context string.
pub const MAX_CONTEXT_BYTES: usize = 255;

/// Subtensor consensus maximum logical SHAKE128 bytes per `ExpandA` polynomial in verification.
pub const REJ_NTT_MAX_BYTES: usize = sample::REJ_NTT_MAX_BYTES;

/// Subtensor consensus maximum logical SHAKE256 bytes for `SampleInBall` in verification.
pub const SAMPLE_IN_BALL_MAX_BYTES: usize = sample::SAMPLE_IN_BALL_MAX_BYTES;

/// Pure-mode domain separation byte (`0x00`) prefixed before `|ctx| || ctx || M`.
const PURE_MODE_PREFIX: u8 = 0;

const _: () = assert!(
    PUBLIC_KEY_BYTES == 32 + field::K * field::T1_POLY_BYTES
        && SECRET_KEY_BYTES
            == 32
                + 32
                + TR_BYTES
                + (field::RANK_L + field::K) * field::ETA_POLY_BYTES
                + field::K * field::T0_POLY_BYTES
        && SIGNATURE_BYTES
            == field::C_TILDE_BYTES + field::RANK_L * field::Z_POLY_BYTES + field::HINT_BYTES,
    "ML-DSA-65 encoded sizes match FIPS 204 Table 2"
);

/// Caller-owned working memory for [`keygen_from_seed`]: `6,144` bytes (`6 KiB`).
///
/// Holds secret polynomials during key generation, is wiped before returning and on drop, is
/// neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct KeygenScratch {
    /// Transformed secret vector `s1_hat`.
    s1_hat: [Poly; field::RANK_L],
    /// Current row accumulator `t[row]`.
    row: Poly,
}

const _: () = assert!(
    size_of::<KeygenScratch>() == 6 * size_of::<Poly>()
        && size_of::<KeygenScratch>() == 6_144
        && align_of::<KeygenScratch>() == align_of::<i32>(),
    "KeygenScratch is 6 polynomials (6,144 bytes) with no padding"
);

impl KeygenScratch {
    /// An empty zeroed scratch workspace.
    pub const EMPTY: Self = Self { s1_hat: [Poly::ZERO; field::RANK_L], row: Poly::ZERO };

    /// Borrows both working areas disjointly.
    pub(crate) const fn parts_mut(&mut self) -> (&mut [Poly; field::RANK_L], &mut Poly) {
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
        f.write_str("KeygenScratch(<redacted>)")
    }
}

/// Disjoint mutable borrows of [`SignScratch`]'s three working areas.
pub(crate) struct SignParts<'scratch> {
    /// Commitment vector `w` (later overwritten with `w - c * s2`).
    pub commitment: &'scratch mut [Poly; field::K],
    /// Transformed challenge polynomial `c_hat`.
    pub c_hat: &'scratch mut Poly,
    /// Temporary working polynomial.
    pub work: &'scratch mut Poly,
}

/// Disjoint mutable borrows of [`VerifyScratch`]'s three working areas.
pub(crate) struct VerifyParts<'scratch> {
    /// Transformed response vector `z_hat`.
    pub z_hat: &'scratch mut [Poly; field::RANK_L],
    /// Transformed challenge polynomial `c_hat`.
    pub c_hat: &'scratch mut Poly,
    /// Row accumulator polynomial.
    pub row: &'scratch mut Poly,
}

/// Caller-owned working memory for ML-DSA-65 signing: `8,192` bytes (`8 KiB`).
///
/// Holds secret intermediate polynomials during signing, is wiped before returning and on drop,
/// is neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct SignScratch {
    /// Commitment vector `w` (later overwritten in place with `w - c * s2`).
    commitment: [Poly; field::K],
    /// Transformed challenge polynomial `c_hat`.
    c_hat: Poly,
    /// Temporary polynomial for `y[col]`, `c * s1[col]`, `c * s2[row]`, and `c * t0[row]`.
    work: Poly,
}

const _: () = assert!(
    size_of::<SignScratch>() == 8 * size_of::<Poly>()
        && size_of::<SignScratch>() == 8_192
        && align_of::<SignScratch>() == align_of::<i32>(),
    "SignScratch is 8 polynomials (8,192 bytes) with no padding"
);

impl SignScratch {
    /// An empty zeroed scratch workspace.
    pub const EMPTY: Self =
        Self { commitment: [Poly::ZERO; field::K], c_hat: Poly::ZERO, work: Poly::ZERO };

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
        f.write_str("SignScratch(<redacted>)")
    }
}

/// Caller-owned working memory for ML-DSA-65 verification: `7,168` bytes (`7 KiB`).
///
/// Operates exclusively on public inputs (public key, message representative, and signature).
#[repr(C)]
pub struct VerifyScratch {
    /// Transformed response vector `z_hat`.
    z_hat: [Poly; field::RANK_L],
    /// Transformed challenge polynomial `c_hat`.
    c_hat: Poly,
    /// Current row accumulator `A[row] * z_hat - c_hat * (t1[row] * 2^d)_hat`, then `w'_Approx`.
    row: Poly,
}

const _: () = assert!(
    size_of::<VerifyScratch>() == 7 * size_of::<Poly>()
        && size_of::<VerifyScratch>() == 7_168
        && align_of::<VerifyScratch>() == align_of::<i32>(),
    "VerifyScratch is 7 polynomials (7,168 bytes) with no padding"
);

impl VerifyScratch {
    /// An empty zeroed verification scratch workspace.
    pub const EMPTY: Self =
        Self { z_hat: [Poly::ZERO; field::RANK_L], c_hat: Poly::ZERO, row: Poly::ZERO };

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
        f.write_str("VerifyScratch(..)")
    }
}

/// Reasons a FIPS 204 context string is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextError {
    /// Context length exceeds [`MAX_CONTEXT_BYTES`] (`255`).
    TooLong,
}

impl fmt::Display for ContextError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => f.write_str("ML-DSA context exceeds 255 bytes"),
        }
    }
}

impl Error for ContextError {}

/// Reasons an encoded ML-DSA-65 secret key is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyDecodeError {
    /// A packed `s1` or `s2` nibble exceeds `2 * eta = 8`.
    InvalidSecretCoefficient,
}

impl fmt::Display for KeyDecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSecretCoefficient => {
                f.write_str("ML-DSA secret key contains a coefficient outside [-4, 4]")
            }
        }
    }
}

impl Error for KeyDecodeError {}

/// Reasons ML-DSA-65 signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// Context length exceeds [`MAX_CONTEXT_BYTES`] (`255`).
    ContextTooLong,
    /// The encoded secret key contains an out-of-range `s1` or `s2` coefficient.
    InvalidSecretKey,
    /// The rejection sampling counter reached its `u16` limit without producing a signature.
    RejectionLimitExceeded,
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ContextTooLong => "ML-DSA context exceeds 255 bytes",
            Self::InvalidSecretKey => "ML-DSA secret key contains a coefficient outside [-4, 4]",
            Self::RejectionLimitExceeded => "ML-DSA signing rejection counter reached its limit",
        })
    }
}

impl Error for SignError {}

/// An encoded FIPS 204 ML-DSA-65 public (verifying) key.
///
/// Every 1,952-byte array is a canonical ML-DSA-65 public key because `t1` uses all 10 bits per
/// coefficient (`[0, 1023]`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VerifyingKey {
    /// The 1,952-byte FIPS 204 encoding `rho || t1`.
    bytes: [u8; PUBLIC_KEY_BYTES],
}

const _: () = assert!(
    size_of::<VerifyingKey>() == PUBLIC_KEY_BYTES && align_of::<VerifyingKey>() == 1,
    "VerifyingKey has the exact layout of its 1,952-byte encoding"
);

impl VerifyingKey {
    /// The all-zero verifying key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; PUBLIC_KEY_BYTES] };

    /// Borrows the 1,952-byte FIPS 204 encoding.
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
    /// Verifies pure-mode `signature` over `context` and `message` under this key.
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
    /// Verifies `signature` over precomputed message representative `mu` under this key.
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
        f.write_str("VerifyingKey(..)")
    }
}

/// A validated FIPS 204 ML-DSA-65 secret (signing) key.
///
/// The key bytes are wiped on drop. The type is neither `Clone` nor `PartialEq`, and its `Debug`
/// output holds no key material.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct SigningKey {
    /// The 4,032-byte FIPS 204 encoding `rho || K || tr || s1 || s2 || t0`.
    bytes: [u8; SECRET_KEY_BYTES],
}

const _: () = assert!(
    size_of::<SigningKey>() == SECRET_KEY_BYTES && align_of::<SigningKey>() == 1,
    "SigningKey has the exact layout of its 4,032-byte encoding"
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
        keygen::from_seed(seed, scratch, output_public, &mut output_secret.bytes);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Validates `bytes` and copies them into `output`, wiping `output` on error.
    pub fn decode_into(
        bytes: &[u8; SECRET_KEY_BYTES],
        output: &mut Self,
    ) -> Result<(), KeyDecodeError> {
        if !sign::validate_secret_key_bytes(bytes) {
            output.zeroize();
            return Err(KeyDecodeError::InvalidSecretCoefficient);
        }
        output.bytes = *bytes;
        Ok(())
    }

    /// Exposes the raw 4,032-byte FIPS 204 secret key encoding.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; SECRET_KEY_BYTES] {
        &self.bytes
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Copies the embedded 64-byte public key hash `tr` into `output`.
    pub fn tr(&self, output: &mut [u8; TR_BYTES]) {
        sign::copy_secret_tr(&self.bytes, output);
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
        sign::with_context(&self.bytes, context, message, rnd, scratch, output_signature)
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
        sign::deterministic(&self.bytes, context, message, scratch, output_signature)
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
        sign::for_mu(&self.bytes, mu, rnd, scratch, output_signature)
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
        f.write_str("SigningKey(<redacted>)")
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Derives an ML-DSA-65 public/secret key pair from a 32-byte seed `xi` (FIPS 204 Algorithm 6),
/// streaming `A` one polynomial at a time so peak working memory stays at `6,144` bytes.
///
/// Wipes `scratch` and dead stack frames before returning.
pub fn keygen_from_seed(
    seed: &[u8; SEED_BYTES],
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; SECRET_KEY_BYTES],
) {
    keygen::from_seed(seed, scratch, output_public, output_secret);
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
/// Computes the FIPS 204 pure-mode message representative
/// `mu = SHAKE256(tr || [0x00, ctx.len()] || ctx || message, 64)`.
///
/// Fails with [`ContextError::TooLong`] if `context.len() > 255`.
pub fn compute_mu(
    tr: &[u8; TR_BYTES],
    context: &[u8],
    message: &[u8],
    output: &mut [u8; MU_BYTES],
) -> Result<(), ContextError> {
    let Ok(context_len) = u8::try_from(context.len()) else { return Err(ContextError::TooLong) };
    let mut xof = Shake256::EMPTY;
    xof.update(tr);
    xof.update(&[PURE_MODE_PREFIX, context_len]);
    xof.update(context);
    xof.update(message);
    let mut reader = xof.reader();
    reader.squeeze(output);
    Ok(())
}

/// Public-input [`compute_mu`] for verification without DIT barriers or scratch wiping.
pub(crate) fn compute_mu_public(
    tr: &[u8; TR_BYTES],
    context: &[u8],
    message: &[u8],
    output: &mut [u8; MU_BYTES],
) -> Result<(), ContextError> {
    let Ok(context_len) = u8::try_from(context.len()) else { return Err(ContextError::TooLong) };
    let mut xof = Shake256::EMPTY;
    xof.update_public(tr);
    xof.update_public(&[PURE_MODE_PREFIX, context_len]);
    xof.update_public(context);
    xof.update_public(message);
    let mut reader = xof.reader_public();
    reader.squeeze_public(output);
    Ok(())
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Signs `message` under FIPS 204 pure-mode `context` with caller-supplied randomness `rnd`
/// (pass `[0; 32]` for deterministic signing).
pub fn sign_with_context(
    secret_key: &[u8; SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    rnd: &[u8; RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    sign::with_context(secret_key, context, message, rnd, scratch, output_signature)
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
    sign::deterministic(secret_key, context, message, scratch, output_signature)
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
    sign::for_mu(secret_key, mu, rnd, scratch, output_signature)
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
///
/// Callers streaming large messages (such as Subtensor's 16 MiB transaction payloads) must
/// compute `mu = SHAKE256(tr || [0x00, ctx.len()] || ctx || message, 64)` from `public_key`'s own
/// `tr = SHAKE256(public_key, 64)`.
#[must_use]
pub fn verify_mu(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    mu: &[u8; MU_BYTES],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    verify::from_mu(public_key, mu, signature, scratch)
}
