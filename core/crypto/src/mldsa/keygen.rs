//! FIPS 204 ML-DSA-65 key generation (`KeyGen_internal`) with row-streamed `ExpandA`.

use timing::DataIndependentTiming;
use zeroize::{Zeroize as _, Zeroizing};

use crate::hash::keccak::Shake256;
use crate::mldsa::poly::Poly;
use crate::mldsa::{self, KeygenScratch, field, pack, sample};
use crate::wipe::SecretBytes;

/// Bytes of a public matrix seed `rho` or secret signing key `K`.
const SEED_32_BYTES: usize = 32;

/// Bytes of the secret noise seed `rho_prime` or combined `rho || K` header.
const SEED_64_BYTES: usize = 64;

/// Bytes of the SHAKE256 seed expansion: `rho (32) || rho_prime (64) || K (32)`.
const EXPANDED_SEED_BYTES: usize = 128;

/// Words of stack below [`from_seed`]'s frame cleared by [`timing::wipe_stack`].
const KEYGEN_STACK_WORDS: usize = 512;

/// Domain tag `[K, L] = [6, 5]` appended to `xi` in FIPS 204 Algorithm 6.
const DOMAIN_KL: [u8; 2] = [6, 5];

/// Output slices for the `K = 6` keygen rows.
struct RowOutputs<'output> {
    /// Packed `t1` slice (`K * 320` bytes).
    pk_t1: &'output mut [u8],
    /// Packed `s2` slice (`K * 128` bytes).
    sk_s2: &'output mut [u8],
    /// Packed `t0` slice (`K * 416` bytes).
    sk_t0: &'output mut [u8],
}

/// Derives an ML-DSA-65 public/secret key pair from `seed`, wiping `scratch` and dead stack
/// frames before returning.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub(crate) fn from_seed(
    seed: &[u8; mldsa::SEED_BYTES],
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; mldsa::PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; mldsa::SECRET_KEY_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    expand_keypair(seed, scratch, output_public, output_secret);
    scratch.zeroize();
    timing::wipe_stack::<KEYGEN_STACK_WORDS>();
}

/// Core key generation body running inside the DIT guard.
fn expand_keypair(
    seed: &[u8; mldsa::SEED_BYTES],
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; mldsa::PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; mldsa::SECRET_KEY_BYTES],
) {
    let mut expanded = Zeroizing::new(SecretBytes::<EXPANDED_SEED_BYTES>::ZERO);
    {
        let mut xof = Zeroizing::new(Shake256::EMPTY);
        xof.update(seed);
        xof.update(&DOMAIN_KL);
        let mut reader = Zeroizing::new(xof.reader());
        reader.squeeze(expanded.expose_secret_mut());
    }
    let Some((rho, after_rho)) = expanded.expose_secret().split_first_chunk::<SEED_32_BYTES>()
    else {
        return;
    };
    let Some((rho_prime, after_rho_prime)) = after_rho.split_first_chunk::<SEED_64_BYTES>() else {
        return;
    };
    let Some(cap_k) = after_rho_prime.first_chunk::<SEED_32_BYTES>() else { return };

    {
        let Some((pk_rho, pk_t1)) = output_public.split_first_chunk_mut::<SEED_32_BYTES>() else {
            return;
        };
        *pk_rho = *rho;

        let Some((sk_rho, rest)) = output_secret.split_first_chunk_mut::<SEED_32_BYTES>() else {
            return;
        };
        let Some((sk_k, rest)) = rest.split_first_chunk_mut::<SEED_32_BYTES>() else { return };
        let Some((_, rest)) = rest.split_first_chunk_mut::<{ mldsa::TR_BYTES }>() else { return };
        *sk_rho = *rho;
        *sk_k = *cap_k;

        let Some((sk_s1, rest)) = rest.split_at_mut_checked(field::RANK_L * field::ETA_POLY_BYTES)
        else {
            return;
        };
        let Some((sk_s2, sk_t0)) = rest.split_at_mut_checked(field::K * field::ETA_POLY_BYTES)
        else {
            return;
        };

        let (s1_hat, row_poly, work_poly) = scratch.parts_mut();
        expand_and_pack_s1(rho_prime, s1_hat, sk_s1);
        let mut outputs = RowOutputs { pk_t1, sk_s2, sk_t0 };
        compute_and_pack_rows(rho, rho_prime, s1_hat, row_poly, work_poly, &mut outputs);
    }

    if let Some((_, after_rho_k)) = output_secret.split_first_chunk_mut::<SEED_64_BYTES>()
        && let Some((sk_tr, _)) = after_rho_k.split_first_chunk_mut::<{ mldsa::TR_BYTES }>()
    {
        mldsa::compute_tr(output_public, sk_tr);
    }
}

/// Samples `s1[0..L]`, packs each polynomial into `output_s1`, and transforms each into NTT form.
fn expand_and_pack_s1(
    rho_prime: &[u8; SEED_64_BYTES],
    s1_hat: &mut [Poly; field::RANK_L],
    output_s1: &mut [u8],
) {
    let (s1_chunks, _) = output_s1.as_chunks_mut::<{ field::ETA_POLY_BYTES }>();
    let mut nonce: u16 = 0;
    // reason: `s1_hat` has `L = 5` polynomials and `output_s1` is `L * 128` bytes.
    for (poly, out_chunk) in s1_hat.iter_mut().zip(s1_chunks) {
        sample::rej_bounded_poly(rho_prime, nonce, poly);
        pack::eta(poly, out_chunk);
        poly.ntt();
        nonce = nonce.wrapping_add(1);
    }
}

/// Computes `t = A * s1 + s2` row by row, applies `Power2Round`, and packs `t1`, `s2`, and `t0`.
fn compute_and_pack_rows(
    rho: &[u8; SEED_32_BYTES],
    rho_prime: &[u8; SEED_64_BYTES],
    s1_hat: &[Poly; field::RANK_L],
    scratch_row: &mut Poly,
    scratch_work: &mut Poly,
    output_rows: &mut RowOutputs<'_>,
) {
    let (t1_chunks, _) = output_rows.pk_t1.as_chunks_mut::<{ field::T1_POLY_BYTES }>();
    let (s2_chunks, _) = output_rows.sk_s2.as_chunks_mut::<{ field::ETA_POLY_BYTES }>();
    let (t0_chunks, _) = output_rows.sk_t0.as_chunks_mut::<{ field::T0_POLY_BYTES }>();
    let mut row_byte: u8 = 0;
    let mut s2_nonce: u16 = 5;
    // reason: all three output slices hold `K = 6` polynomial chunks by construction.
    for ((t1_out, s2_out), t0_out) in t1_chunks.iter_mut().zip(s2_chunks).zip(t0_chunks) {
        scratch_row.clear();
        let mut col_byte: u8 = 0;
        for s1_poly in s1_hat {
            sample::rej_ntt_poly_unbounded(rho, col_byte, row_byte, scratch_work);
            scratch_row.pointwise_mont_add(scratch_work, s1_poly);
            col_byte = col_byte.wrapping_add(1);
        }
        scratch_row.inverse_ntt();
        sample::rej_bounded_poly(rho_prime, s2_nonce, scratch_work);
        pack::eta(scratch_work, s2_out);
        scratch_row.add_assign(scratch_work);
        scratch_row.freeze();
        // reason: both polynomials hold `N = 256` coefficients by their type.
        for (t0_slot, t1_slot) in
            scratch_row.coefficients_mut().iter_mut().zip(scratch_work.coefficients_mut())
        {
            let (high, low) = field::power2round(*t0_slot);
            *t1_slot = high;
            *t0_slot = low;
        }
        pack::t1(scratch_work, t1_out);
        pack::t0(scratch_row, t0_out);
        row_byte = row_byte.wrapping_add(1);
        s2_nonce = s2_nonce.wrapping_add(1);
    }
}
