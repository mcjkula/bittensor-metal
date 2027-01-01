//! FIPS 204 ML-DSA-87 (Category 5) signature verification sharing the `mldsa` field, NTT,
//! `gamma2 = (q - 1) / 32` `w1` decomposition, 20-bit `z` packing, and bounded `ExpandA` /
//! `SampleInBall` core.
//!
//! All operations are `no_std`, allocation-free, panic-free, and take a caller-owned
//! [`VerifyScratch`] (`9,216` bytes, 9 polynomials). The same [`VerifyScratch`] can also verify
//! ML-DSA-44 and ML-DSA-65 signatures without additional working memory.

use core::fmt;

use zeroize::Zeroize;

use crate::hash::keccak::{self, Shake256};
use crate::mldsa::poly::Poly;
use crate::mldsa::sample::{self, BlockSource};
use crate::mldsa::{self, ContextError, field, ml44, pack};

/// Matrix row dimension `k` of ML-DSA-87.
const K: usize = 8;

/// Matrix column dimension `l` of ML-DSA-87.
const RANK_L: usize = 7;

/// Secret coefficient bound `eta` of ML-DSA-87.
const ETA: i32 = 2;

/// Challenge Hamming weight `tau` of ML-DSA-87.
const TAU: usize = 60;

/// Rejection bound offset `beta = tau * eta = 120` of ML-DSA-87.
const BETA: i32 = 120;

/// Maximum hint weight `omega` of ML-DSA-87.
const OMEGA: usize = 75;

/// Bytes of the commitment hash `c_tilde` (`lambda / 4 = 256 / 4 = 64`).
const C_TILDE_BYTES: usize = 64;

/// Bytes of `rho` inside an encoded public key.
const RHO_BYTES: usize = 32;

/// Bytes of the packed `z` vector inside a signature (`7 * 640 = 4,480`).
const SIG_Z_BYTES: usize = RANK_L * field::Z_POLY_BYTES;

/// Bytes of the packed hint vector `h` (`omega + k = 83`).
const HINT_BYTES: usize = OMEGA + K;

/// Minimum canonical encoded `z` value `BETA + 1 = 121`.
const Z_MIN_VALID: u32 = 121;

/// Count of canonical encoded `z` values `2 * (GAMMA1 - BETA) - 1 = 1_048_335`.
const Z_VALID_SPAN: u32 = 1_048_335;

/// Bytes of an encoded ML-DSA-87 public key (`rho || t1`).
pub const PUBLIC_KEY_BYTES: usize = 2_592;

/// Bytes of an encoded ML-DSA-87 signature (`c_tilde || z || h`).
pub const SIGNATURE_BYTES: usize = 4_627;

/// Bytes of the message representative `mu`.
pub const MU_BYTES: usize = mldsa::MU_BYTES;

/// Bytes of the public key digest `tr = SHAKE256(pk, 64)`.
pub const TR_BYTES: usize = mldsa::TR_BYTES;

/// Maximum length in bytes of a FIPS 204 pure-mode context string.
pub const MAX_CONTEXT_BYTES: usize = mldsa::MAX_CONTEXT_BYTES;

const _: () = assert!(
    TAU == 60
        && ETA == 2
        && BETA == 120
        && PUBLIC_KEY_BYTES == RHO_BYTES + K * field::T1_POLY_BYTES
        && SIGNATURE_BYTES == C_TILDE_BYTES + SIG_Z_BYTES + HINT_BYTES
        && Z_MIN_VALID == BETA.cast_unsigned() + 1
        && Z_VALID_SPAN == 2 * (field::GAMMA1 - BETA).cast_unsigned() - 1,
    "ML-DSA-87 parameters and encoded sizes match FIPS 204 Tables 1-2"
);

/// Caller-owned working memory for ML-DSA-87 verification: `9,216` bytes (`9 KiB`).
///
/// Operates exclusively on public inputs and can also verify ML-DSA-44 and ML-DSA-65 signatures
/// without allocating separate level-specific scratch buffers.
#[repr(C)]
pub struct VerifyScratch {
    /// Transformed response vector `z_hat`.
    z_hat: [Poly; RANK_L],
    /// Transformed challenge polynomial `c_hat`.
    c_hat: Poly,
    /// Current row accumulator `A[row] * z_hat - c_hat * (t1[row] * 2^d)_hat`, then `w'_Approx`.
    row: Poly,
}

const _: () = assert!(
    size_of::<VerifyScratch>() == 9 * size_of::<Poly>()
        && size_of::<VerifyScratch>() == 9_216
        && align_of::<VerifyScratch>() == align_of::<i32>(),
    "ML-DSA-87 VerifyScratch is 9 polynomials (9,216 bytes) with no padding"
);

impl VerifyScratch {
    /// An empty zeroed verification scratch workspace.
    pub const EMPTY: Self =
        Self { z_hat: [Poly::ZERO; RANK_L], c_hat: Poly::ZERO, row: Poly::ZERO };

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Verifies a pure-mode ML-DSA-44 signature reusing this scratch workspace.
    #[must_use]
    pub fn verify_ml44(
        &mut self,
        public_key: &[u8; ml44::PUBLIC_KEY_BYTES],
        context: &[u8],
        message: &[u8],
        signature: &[u8; ml44::SIGNATURE_BYTES],
    ) -> bool {
        let Some((z_hat, _)) = self.z_hat.split_first_chunk_mut::<4>() else { return false };
        let mut parts = ml44::VerifyParts { z_hat, c_hat: &mut self.c_hat, row: &mut self.row };
        ml44::verify::with_context_parts(public_key, context, message, signature, &mut parts)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Verifies a pure-mode ML-DSA-65 signature reusing this scratch workspace.
    #[must_use]
    pub fn verify_ml65(
        &mut self,
        public_key: &[u8; mldsa::PUBLIC_KEY_BYTES],
        context: &[u8],
        message: &[u8],
        signature: &[u8; mldsa::SIGNATURE_BYTES],
    ) -> bool {
        let Some((z_hat, _)) = self.z_hat.split_first_chunk_mut::<{ field::RANK_L }>() else {
            return false;
        };
        let mut parts = mldsa::VerifyParts { z_hat, c_hat: &mut self.c_hat, row: &mut self.row };
        mldsa::verify::with_context_parts(public_key, context, message, signature, &mut parts)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Verifies a pure-mode ML-DSA-87 signature using this scratch workspace.
    #[must_use]
    pub fn verify_ml87(
        &mut self,
        public_key: &[u8; PUBLIC_KEY_BYTES],
        context: &[u8],
        message: &[u8],
        signature: &[u8; SIGNATURE_BYTES],
    ) -> bool {
        verify(public_key, context, message, signature, self)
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
        f.write_str("Ml87VerifyScratch(..)")
    }
}

/// An encoded FIPS 204 ML-DSA-87 public (verifying) key.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VerifyingKey {
    /// The 2,592-byte FIPS 204 encoding `rho || t1`.
    bytes: [u8; PUBLIC_KEY_BYTES],
}

const _: () = assert!(
    size_of::<VerifyingKey>() == PUBLIC_KEY_BYTES && align_of::<VerifyingKey>() == 1,
    "ML-DSA-87 VerifyingKey has the exact layout of its 2,592-byte encoding"
);

impl VerifyingKey {
    /// The all-zero verifying key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; PUBLIC_KEY_BYTES] };

    /// Borrows the 2,592-byte FIPS 204 encoding.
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
        verify_with_context(&self.bytes, context, message, signature, scratch)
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
        verify_from_mu(&self.bytes, mu, signature, scratch)
    }

    /// Copies `bytes` into this verifying key in place.
    pub const fn fill(&mut self, bytes: &[u8; PUBLIC_KEY_BYTES]) {
        self.bytes = *bytes;
    }
}

impl fmt::Debug for VerifyingKey {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ml87VerifyingKey(..)")
    }
}

/// Direct public SHAKE256 sponge for 64-byte ML-DSA-87 `c_tilde`.
struct PublicShake256C64 {
    /// 25-lane Keccak state.
    lanes: [u64; keccak::LANES],
}

impl PublicShake256C64 {
    /// Initializes a padded SHAKE256 sponge for 64-byte `c_tilde` (8 lanes `< 17`).
    fn from_c_tilde(c_tilde: &[u8; C_TILDE_BYTES]) -> Self {
        let mut lanes = [0_u64; keccak::LANES];
        let (words, _) = c_tilde.as_chunks::<{ sample::LANE_BYTES }>();
        // reason: `c_tilde` is 64 bytes (8 lanes), fitting in the leading 8 of 25 Keccak lanes.
        for (lane, &word) in lanes.iter_mut().zip(words) {
            *lane = u64::from_le_bytes(word);
        }
        lanes[8] = u64::from(sample::SHAKE_SUFFIX);
        lanes[sample::SHAKE256_RATE_LANES - 1] |= sample::KECCAK_FINAL_LANE_BIT;
        Self { lanes }
    }
}

impl BlockSource for PublicShake256C64 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn advance(&mut self) {
        keccak::permute_public(&mut self.lanes);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn block(&self) -> &[u64] {
        &self.lanes[..sample::SHAKE256_RATE_LANES]
    }
}

/// Samples the sparse challenge polynomial `c` (`tau = 60`) under Subtensor's consensus bound
/// (`<= 221` logical SHAKE256 bytes = 8 sign bytes + 213 index bytes).
// reason: stack-frame barrier keeping the 200-byte public SHAKE256 sponge out of verify's frame.
#[inline(never)]
fn in_ball_bounded(c_tilde: &[u8; C_TILDE_BYTES], output: &mut Poly) -> bool {
    let mut sponge = PublicShake256C64::from_c_tilde(c_tilde);
    sample::in_ball_tau_from_source(
        &mut sponge,
        TAU,
        sample::SAMPLE_IN_BALL_MAX_INDEX_BYTES,
        output,
    )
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
/// Verifies a FIPS 204 pure-mode ML-DSA-87 `signature` over `context` and `message` under
/// `public_key` with Subtensor consensus bounded rejection sampling.
#[must_use]
pub fn verify(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    verify_with_context(public_key, context, message, signature, scratch)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies an ML-DSA-87 `signature` over a caller-computed 64-byte message representative `mu`
/// under `public_key` with Subtensor consensus bounded rejection sampling.
#[must_use]
pub fn verify_mu(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    mu: &[u8; MU_BYTES],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    verify_from_mu(public_key, mu, signature, scratch)
}

/// Core pure-mode ML-DSA-87 verification implementation.
fn verify_with_context(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    let mut tr = [0_u8; TR_BYTES];
    compute_tr(public_key, &mut tr);
    let mut mu = [0_u8; MU_BYTES];
    if mldsa::compute_mu_public(&tr, context, message, &mut mu).is_err() {
        return false;
    }
    verify_from_mu(public_key, &mu, signature, scratch)
}

/// Core precomputed-`mu` ML-DSA-87 verification implementation.
fn verify_from_mu(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    mu: &[u8; MU_BYTES],
    signature: &[u8; SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    let Some((rho, pk_t1)) = public_key.split_first_chunk::<RHO_BYTES>() else { return false };
    let Some((c_tilde, after_c)) = signature.split_first_chunk::<C_TILDE_BYTES>() else {
        return false;
    };
    let Some((sig_z_bytes, sig_hints)) = after_c.split_at_checked(SIG_Z_BYTES) else {
        return false;
    };
    if !pack::validate_hints_slice(sig_hints, OMEGA, K) {
        return false;
    }
    let (sig_z_chunks, _) = sig_z_bytes.as_chunks::<{ field::Z_POLY_BYTES }>();
    // reason: `scratch.z_hat` and `sig_z_chunks` both hold `RANK_L = 7` polynomials.
    for (z_poly, z_chunk) in scratch.z_hat.iter_mut().zip(sig_z_chunks) {
        if !pack::unpack_z_checked_with(z_chunk, Z_MIN_VALID, Z_VALID_SPAN, z_poly) {
            return false;
        }
    }
    for z_poly in &mut scratch.z_hat {
        z_poly.ntt();
    }
    if !in_ball_bounded(c_tilde, &mut scratch.c_hat) {
        return false;
    }
    scratch.c_hat.ntt();

    let mut xof = Shake256::EMPTY;
    xof.update_public(mu);
    let mut w1_row = [0_u8; field::W1_POLY_BYTES];
    let (t1_chunks, _) = pk_t1.as_chunks::<{ field::T1_POLY_BYTES }>();
    for (row_index, t1_chunk) in t1_chunks.iter().enumerate() {
        let row_byte = u8::try_from(row_index).unwrap_or(0);
        pack::unpack_t1_shifted(t1_chunk, &mut scratch.row);
        scratch.row.ntt();
        scratch.row.pointwise_mont_neg_mul_assign(&scratch.c_hat);
        for (col_index, z_poly) in scratch.z_hat.iter().enumerate() {
            let col_byte = u8::try_from(col_index).unwrap_or(0);
            if !sample::rej_ntt_poly_bounded_mul_add(
                rho,
                col_byte,
                row_byte,
                z_poly,
                &mut scratch.row,
            ) {
                return false;
            }
        }
        // reason: ML-DSA-87 sums 8 Montgomery products (`|c| < 8q`), while `inverse_ntt` requires
        // `|c| < 6q`; `reduce32` brings every coefficient into `(-q, q)`.
        scratch.row.reduce32();
        scratch.row.inverse_ntt();
        pack::w1_from_high_bits(&scratch.row, &mut w1_row);
        pack::apply_row_hints_slice(&scratch.row, sig_hints, OMEGA, row_index, &mut w1_row);
        xof.update_public(&w1_row);
    }

    let mut computed_c_tilde = [0_u8; C_TILDE_BYTES];
    let mut reader = xof.reader_public();
    reader.squeeze_public(&mut computed_c_tilde);
    *c_tilde == computed_c_tilde
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::boxed::Box;
    use alloc::format;

    use super::*;

    #[test]
    fn ml87_context_over_255_and_malformed_hints_and_z_are_rejected() {
        let mut scratch = Box::new(VerifyScratch::EMPTY);
        let pk = VerifyingKey::ZERO;
        let mut sig = Box::new([0_u8; SIGNATURE_BYTES]);
        assert!(!pk.verify(&[0_u8; 256], b"msg", &sig, &mut scratch));
        assert_eq!(format!("{pk:?}"), "Ml87VerifyingKey(..)");
        assert_eq!(format!("{scratch:?}"), "Ml87VerifyScratch(..)");

        // Valid empty hints with all-zero `z` fails `|z| < GAMMA1 - BETA` (`v = 0 < 121`).
        assert!(!pk.verify(b"", b"", &sig, &mut scratch));

        // Non-zero trailing byte in hints is rejected.
        sig[C_TILDE_BYTES + SIG_Z_BYTES] = 1;
        assert!(!pack::validate_hints_slice(&sig[C_TILDE_BYTES + SIG_Z_BYTES..], OMEGA, K));
        // End exceeding `OMEGA = 75` is rejected.
        sig[C_TILDE_BYTES + SIG_Z_BYTES] = 0;
        sig[SIGNATURE_BYTES - 1] = 76;
        assert!(!pack::validate_hints_slice(&sig[C_TILDE_BYTES + SIG_Z_BYTES..], OMEGA, K));
        scratch.zeroize();
    }

    #[test]
    fn ml87_scratch_verifies_ml44_and_ml65_signatures() {
        let mut scratch = Box::new(VerifyScratch::EMPTY);

        let mut kg44 = Box::new(ml44::KeygenScratch::EMPTY);
        let mut sign44 = Box::new(ml44::SignScratch::EMPTY);
        let mut pk44 = ml44::VerifyingKey::ZERO;
        let mut sk44 = ml44::SigningKey::ZERO;
        ml44::SigningKey::generate_into(
            &[0x44; mldsa::SEED_BYTES],
            &mut kg44,
            &mut pk44,
            &mut sk44,
        );
        let mut sig44 = [0_u8; ml44::SIGNATURE_BYTES];
        sk44.sign_deterministic(b"ctx44", b"msg44", &mut sign44, &mut sig44).unwrap();
        assert!(scratch.verify_ml44(pk44.as_bytes(), b"ctx44", b"msg44", &sig44));
        sig44[0] ^= 1;
        assert!(!scratch.verify_ml44(pk44.as_bytes(), b"ctx44", b"msg44", &sig44));

        let mut kg65 = Box::new(mldsa::KeygenScratch::EMPTY);
        let mut sign65 = Box::new(mldsa::SignScratch::EMPTY);
        let mut pk65 = mldsa::VerifyingKey::ZERO;
        let mut sk65 = mldsa::SigningKey::ZERO;
        mldsa::SigningKey::generate_into(
            &[0x65; mldsa::SEED_BYTES],
            &mut kg65,
            &mut pk65,
            &mut sk65,
        );
        let mut sig65 = [0_u8; mldsa::SIGNATURE_BYTES];
        sk65.sign_deterministic(b"ctx65", b"msg65", &mut sign65, &mut sig65).unwrap();
        assert!(scratch.verify_ml65(pk65.as_bytes(), b"ctx65", b"msg65", &sig65));
        sig65[0] ^= 1;
        assert!(!scratch.verify_ml65(pk65.as_bytes(), b"ctx65", b"msg65", &sig65));
    }
}
