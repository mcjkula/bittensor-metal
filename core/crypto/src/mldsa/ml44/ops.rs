//! FIPS 204 ML-DSA-44 key generation, signing, and verification built on the shared `mldsa`
//! field, NTT, `t1`/`t0`, and `ExpandA` primitives.

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, Zeroizing};

use crate::hash::keccak::Shake256;
use crate::mldsa::ml44::{self, KeygenScratch, SignScratch, codec};
use crate::mldsa::poly::Poly;
use crate::mldsa::sample::{self, PolyWrite};
use crate::mldsa::{self, SignError, field, pack};
use crate::wipe::{self, SecretBytes};

/// Bytes of `rho` or `K`.
const SEED_32_BYTES: usize = 32;

/// Bytes of `rho_prime` or `rho_prime_prime`.
const SEED_64_BYTES: usize = 64;

/// Byte offset of `tr` inside an encoded secret key (`rho (32) || K (32)`).
const TR_OFFSET: usize = SEED_32_BYTES + SEED_32_BYTES;

/// Bytes of the SHAKE256 keygen expansion: `rho (32) || rho_prime (64) || K (32)`.
const EXPANDED_SEED_BYTES: usize = 128;

/// Domain tag `[K, L] = [4, 4]` appended to `xi` in FIPS 204 Algorithm 6.
const DOMAIN_KL: [u8; 2] = [4, 4];

/// Bytes of the packed `s1 || s2` region inside an ML-DSA-44 secret key (`(4 + 4) * 96 = 768`).
const SECRET_ETA_BYTES: usize = (codec::RANK_L + codec::K) * codec::ETA_POLY_BYTES;

/// Bytes of the packed `z` vector inside an ML-DSA-44 signature (`4 * 576 = 2,304`).
const SIG_Z_BYTES: usize = codec::RANK_L * codec::Z_POLY_BYTES;

/// Maximum starting counter `kappa` so `kappa + col` stays within `u16` for `col < L = 4`.
const MAX_KAPPA: u16 = u16::MAX - 4;

/// Deterministic signing randomness (`rnd = [0; 32]`).
const DETERMINISTIC_RND: [u8; ml44::RND_BYTES] = [0; ml44::RND_BYTES];

/// Words of stack below [`keygen_from_seed`] cleared on exit.
const KEYGEN_STACK_WORDS: usize = 512;

/// Words of stack below [`sign_for_mu`] cleared on exit.
const SIGN_STACK_WORDS: usize = 640;

/// 64-bit bitset words per polynomial row (`256 / 64 = 4`).
const HINT_WORDS_PER_ROW: usize = field::N / 64;

/// Total 64-bit words in the 4-row secret hint bitset (`4 * 4 = 16`, 128 bytes).
const HINT_BITSET_WORDS: usize = codec::K * HINT_WORDS_PER_ROW;

/// Maximum hint weight `omega = 80` as signed `i32` for branchless comparison.
const OMEGA_I32: i32 = crate::cast::truncate_usize_to_u32(codec::OMEGA).cast_signed();

/// Secret 128-byte hint bitset (`K = 4` rows of four 64-bit words), wiped via [`wipe::u64s`].
struct HintBits {
    /// Four 64-bit words per row (`K * 4 = 16` words).
    words: [u64; HINT_BITSET_WORDS],
}

impl HintBits {
    /// An empty zeroed hint bitset.
    const ZERO: Self = Self { words: [0_u64; HINT_BITSET_WORDS] };
}

impl Zeroize for HintBits {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.words);
    }
}

/// Output slices for the `K = 4` keygen rows.
struct RowOutputs<'output> {
    /// Packed `t1` slice (`K * 320` bytes).
    pk_t1: &'output mut [u8],
    /// Packed `s2` slice (`K * 96` bytes).
    sk_s2: &'output mut [u8],
    /// Packed `t0` slice (`K * 416` bytes).
    sk_t0: &'output mut [u8],
}

/// Borrowed slices of a validated 2,560-byte ML-DSA-44 secret key.
struct SecretKeyParts<'key> {
    /// Public matrix seed `rho`.
    rho: &'key [u8; SEED_32_BYTES],
    /// Secret signing key `K`.
    cap_k: &'key [u8; SEED_32_BYTES],
    /// Packed `s1` (`L * 96` bytes).
    s1: &'key [[u8; codec::ETA_POLY_BYTES]],
    /// Packed `s2` (`K * 96` bytes).
    s2: &'key [[u8; codec::ETA_POLY_BYTES]],
    /// Packed `t0` (`K * 416` bytes).
    t0: &'key [[u8; field::T0_POLY_BYTES]],
}

/// Derives an ML-DSA-44 key pair from `seed`, wiping `scratch` and dead stack frames.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub(crate) fn keygen_from_seed(
    seed: &[u8; ml44::SEED_BYTES],
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; ml44::PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; ml44::SECRET_KEY_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    expand_keypair(seed, scratch, output_public, output_secret);
    scratch.zeroize();
    bittensor_timing::wipe_stack::<KEYGEN_STACK_WORDS>();
}

/// Core ML-DSA-44 keygen body inside the DIT guard.
fn expand_keypair(
    seed: &[u8; ml44::SEED_BYTES],
    scratch: &mut KeygenScratch,
    output_public: &mut [u8; ml44::PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; ml44::SECRET_KEY_BYTES],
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
        let Some((_, rest)) = rest.split_first_chunk_mut::<{ ml44::TR_BYTES }>() else { return };
        *sk_rho = *rho;
        *sk_k = *cap_k;
        let Some((sk_s1, rest)) = rest.split_at_mut_checked(codec::RANK_L * codec::ETA_POLY_BYTES)
        else {
            return;
        };
        let Some((sk_s2, sk_t0)) = rest.split_at_mut_checked(codec::K * codec::ETA_POLY_BYTES)
        else {
            return;
        };
        let (s1_hat, row_poly) = scratch.parts_mut();
        expand_and_pack_s1(rho_prime, s1_hat, sk_s1);
        let mut outputs = RowOutputs { pk_t1, sk_s2, sk_t0 };
        compute_and_pack_rows(rho, rho_prime, s1_hat, row_poly, &mut outputs);
    }

    if let Some((_, after_rho_k)) = output_secret.split_first_chunk_mut::<TR_OFFSET>()
        && let Some((sk_tr, _)) = after_rho_k.split_first_chunk_mut::<{ ml44::TR_BYTES }>()
    {
        ml44::compute_tr(output_public, sk_tr);
    }
}

/// Samples `s1[0..4]`, packs each into 96 bytes, and transforms each into NTT form.
fn expand_and_pack_s1(
    rho_prime: &[u8; SEED_64_BYTES],
    s1_hat: &mut [Poly; codec::RANK_L],
    output_s1: &mut [u8],
) {
    let (s1_chunks, _) = output_s1.as_chunks_mut::<{ codec::ETA_POLY_BYTES }>();
    let mut nonce: u16 = 0;
    // reason: `s1_hat` and `s1_chunks` both have `codec::RANK_L` (4) elements.
    for (poly, out_chunk) in s1_hat.iter_mut().zip(s1_chunks) {
        ml44::sample::rej_bounded_poly_pack(rho_prime, nonce, PolyWrite::Assign, poly, out_chunk);
        poly.ntt();
        nonce = nonce.wrapping_add(1);
    }
}

/// Computes `t = A * s1 + s2` row by row, applies `Power2Round`, and packs `t1`, `s2`, and `t0`.
fn compute_and_pack_rows(
    rho: &[u8; SEED_32_BYTES],
    rho_prime: &[u8; SEED_64_BYTES],
    s1_hat: &[Poly; codec::RANK_L],
    scratch_row: &mut Poly,
    output_rows: &mut RowOutputs<'_>,
) {
    let (t1_chunks, _) = output_rows.pk_t1.as_chunks_mut::<{ field::T1_POLY_BYTES }>();
    let (s2_chunks, _) = output_rows.sk_s2.as_chunks_mut::<{ codec::ETA_POLY_BYTES }>();
    let (t0_chunks, _) = output_rows.sk_t0.as_chunks_mut::<{ field::T0_POLY_BYTES }>();
    let mut row_byte: u8 = 0;
    let mut s2_nonce: u16 = 4;
    // reason: `t1_chunks`, `s2_chunks`, and `t0_chunks` all have `codec::K` (4) rows.
    for ((t1_out, s2_out), t0_out) in t1_chunks.iter_mut().zip(s2_chunks).zip(t0_chunks) {
        for (col_index, s1_poly) in s1_hat.iter().enumerate() {
            let col_byte = u8::try_from(col_index).unwrap_or(0);
            let write_mode = if col_index == 0 { PolyWrite::Assign } else { PolyWrite::AddAssign };
            sample::rej_ntt_poly_unbounded_mul(
                rho,
                col_byte,
                row_byte,
                s1_poly,
                write_mode,
                scratch_row,
            );
        }
        scratch_row.inverse_ntt();
        ml44::sample::rej_bounded_poly_pack(
            rho_prime,
            s2_nonce,
            PolyWrite::AddAssign,
            scratch_row,
            s2_out,
        );
        pack::power2round_and_pack_t1_t0(scratch_row, t1_out, t0_out);
        row_byte = row_byte.wrapping_add(1);
        s2_nonce = s2_nonce.wrapping_add(1);
    }
}

/// Returns whether all `s1`/`s2` symbols in `secret_key` are within `0..=4`.
pub(crate) fn validate_secret_key_bytes(secret_key: &[u8; ml44::SECRET_KEY_BYTES]) -> bool {
    parse_secret_key(secret_key).is_ok()
}

/// Copies the 64-byte `tr` embedded in `secret_key` into `output`.
pub(crate) fn copy_secret_tr(
    secret_key: &[u8; ml44::SECRET_KEY_BYTES],
    output: &mut [u8; ml44::TR_BYTES],
) {
    if let Some((_, after_rho_k)) = secret_key.split_first_chunk::<TR_OFFSET>()
        && let Some((tr_slice, _)) = after_rho_k.split_first_chunk::<{ ml44::TR_BYTES }>()
    {
        *output = *tr_slice;
    }
}

/// Parses and validates `secret_key` slices without copying secret bytes.
fn parse_secret_key(
    secret_key: &[u8; ml44::SECRET_KEY_BYTES],
) -> Result<SecretKeyParts<'_>, SignError> {
    let Some((rho, rest)) = secret_key.split_first_chunk::<SEED_32_BYTES>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((cap_k, rest)) = rest.split_first_chunk::<SEED_32_BYTES>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((_, rest)) = rest.split_first_chunk::<{ ml44::TR_BYTES }>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((eta_region, t0_bytes)) = rest.split_at_checked(SECRET_ETA_BYTES) else {
        return Err(SignError::InvalidSecretKey);
    };
    if !codec::validate_eta_bytes(eta_region) {
        return Err(SignError::InvalidSecretKey);
    }
    let Some((s1_bytes, s2_bytes)) =
        eta_region.split_at_checked(codec::RANK_L * codec::ETA_POLY_BYTES)
    else {
        return Err(SignError::InvalidSecretKey);
    };
    let (s1, _) = s1_bytes.as_chunks::<{ codec::ETA_POLY_BYTES }>();
    let (s2, _) = s2_bytes.as_chunks::<{ codec::ETA_POLY_BYTES }>();
    let (t0, _) = t0_bytes.as_chunks::<{ field::T0_POLY_BYTES }>();
    Ok(SecretKeyParts { rho, cap_k, s1, s2, t0 })
}

/// Signs `message` under pure-mode `context` with caller-supplied randomness `rnd`.
pub(crate) fn sign_with_context(
    secret_key: &[u8; ml44::SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    rnd: &[u8; ml44::RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; ml44::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let mut tr = [0_u8; ml44::TR_BYTES];
    copy_secret_tr(secret_key, &mut tr);
    let mut mu = [0_u8; ml44::MU_BYTES];
    if mldsa::compute_mu(&tr, context, message, &mut mu).is_err() {
        wipe::bytes(output_signature);
        return Err(SignError::ContextTooLong);
    }
    sign_for_mu(secret_key, &mu, rnd, scratch, output_signature)
}

/// Signs `message` deterministically (`rnd = [0; 32]`) under pure-mode `context`.
pub(crate) fn sign_deterministic(
    secret_key: &[u8; ml44::SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; ml44::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    sign_with_context(secret_key, context, message, &DETERMINISTIC_RND, scratch, output_signature)
}

/// Signs precomputed `mu` with `rnd`, wiping `scratch` and dead stack frames before returning.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub(crate) fn sign_for_mu(
    secret_key: &[u8; ml44::SECRET_KEY_BYTES],
    mu: &[u8; ml44::MU_BYTES],
    rnd: &[u8; ml44::RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; ml44::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let _timing_guard = DataIndependentTiming::enable();
    let result = reject_loop(secret_key, mu, rnd, scratch, output_signature);
    if result.is_err() {
        wipe::bytes(output_signature);
    }
    scratch.zeroize();
    bittensor_timing::wipe_stack::<SIGN_STACK_WORDS>();
    result
}

/// Core ML-DSA-44 signing rejection loop running inside the DIT guard.
fn reject_loop(
    secret_key: &[u8; ml44::SECRET_KEY_BYTES],
    mu: &[u8; ml44::MU_BYTES],
    rnd: &[u8; ml44::RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; ml44::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let parts = parse_secret_key(secret_key)?;
    let mut rho_pp = Zeroizing::new(SecretBytes::<SEED_64_BYTES>::ZERO);
    {
        let mut xof = Zeroizing::new(Shake256::EMPTY);
        xof.update(parts.cap_k);
        xof.update(rnd);
        xof.update(mu);
        let mut reader = Zeroizing::new(xof.reader());
        reader.squeeze(rho_pp.expose_secret_mut());
    }
    let Some((output_c_tilde, after_c)) =
        output_signature.split_first_chunk_mut::<{ codec::C_TILDE_BYTES }>()
    else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((sig_z_bytes, sig_hints_slice)) = after_c.split_at_mut_checked(SIG_Z_BYTES) else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some(output_hints) = sig_hints_slice.first_chunk_mut::<{ codec::HINT_BYTES }>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let (output_z, _) = sig_z_bytes.as_chunks_mut::<{ codec::Z_POLY_BYTES }>();
    let mut kappa: u16 = 0;
    let step = u16::try_from(codec::RANK_L).unwrap_or(4);
    // Bound: `kappa` starts at 0 and advances by `L = 4` per rejection up to `MAX_KAPPA`.
    loop {
        compute_commitment_and_challenge(
            parts.rho,
            rho_pp.expose_secret(),
            mu,
            kappa,
            scratch,
            output_c_tilde,
        );
        if try_compute_z(rho_pp.expose_secret(), kappa, parts.s1, scratch, output_z)
            && try_compute_w_minus_cs2(parts.s2, scratch)
            && try_compute_hints(parts.t0, scratch, output_hints)
        {
            return Ok(());
        }
        let Some(next_kappa) = kappa.checked_add(step) else {
            return Err(SignError::RejectionLimitExceeded);
        };
        if next_kappa > MAX_KAPPA {
            return Err(SignError::RejectionLimitExceeded);
        }
        kappa = next_kappa;
    }
}

/// Computes `w = A * y`, hashes `c_tilde = H(mu || w1)`, and samples `c_hat`.
// reason: stack-frame barrier keeping `Shake256` and `w1_row` out of `reject_loop`'s frame.
#[inline(never)]
fn compute_commitment_and_challenge(
    rho: &[u8; SEED_32_BYTES],
    rho_pp: &[u8; SEED_64_BYTES],
    mu: &[u8; ml44::MU_BYTES],
    kappa: u16,
    scratch: &mut SignScratch,
    output_c_tilde: &mut [u8; codec::C_TILDE_BYTES],
) {
    let parts = scratch.parts_mut();
    for col_index in 0..codec::RANK_L {
        let col_u16 = u16::try_from(col_index).unwrap_or(0);
        let col_u8 = u8::try_from(col_index).unwrap_or(0);
        ml44::sample::expand_mask_poly(rho_pp, kappa.wrapping_add(col_u16), parts.work);
        parts.work.ntt();
        let write_mode = if col_index == 0 { PolyWrite::Assign } else { PolyWrite::AddAssign };
        let mut row_u8: u8 = 0;
        for w_row in parts.commitment.iter_mut() {
            sample::rej_ntt_poly_unbounded_mul(rho, col_u8, row_u8, parts.work, write_mode, w_row);
            row_u8 = row_u8.wrapping_add(1);
        }
    }
    let mut xof = Zeroizing::new(Shake256::EMPTY);
    xof.update(mu);
    let mut w1_row = Zeroizing::new(SecretBytes::<{ codec::W1_POLY_BYTES }>::ZERO);
    for w_row in parts.commitment.iter_mut() {
        w_row.inverse_ntt();
        codec::w1_from_high_bits(w_row, w1_row.expose_secret_mut());
        xof.update(w1_row.expose_secret());
    }
    let mut reader = Zeroizing::new(xof.reader());
    reader.squeeze(output_c_tilde);
    ml44::sample::in_ball_secret(output_c_tilde, parts.c_hat);
    parts.c_hat.ntt();
}

/// Computes `z = y + c * s1`, packs `z`, and returns `true` iff `||z||_inf < gamma1 - beta`.
fn try_compute_z(
    rho_pp: &[u8; SEED_64_BYTES],
    kappa: u16,
    s1_chunks: &[[u8; codec::ETA_POLY_BYTES]],
    scratch: &mut SignScratch,
    output_z: &mut [[u8; codec::Z_POLY_BYTES]],
) -> bool {
    let parts = scratch.parts_mut();
    let mut rejected_mask: u32 = 0;
    let mut col_u16: u16 = 0;
    // reason: `s1_chunks` and `output_z` both have `codec::RANK_L` (4) polynomials.
    for (s1_chunk, z_out) in s1_chunks.iter().zip(output_z) {
        codec::unpack_eta(s1_chunk, parts.work);
        parts.work.ntt();
        parts.work.pointwise_mont_mul_assign(parts.c_hat);
        parts.work.inverse_ntt();
        rejected_mask |= ml44::sample::expand_mask_add_check_pack(
            rho_pp,
            kappa.wrapping_add(col_u16),
            parts.work,
            codec::GAMMA1 - codec::BETA,
            z_out,
        );
        col_u16 = col_u16.wrapping_add(1);
    }
    bittensor_timing::is_zero_u32(rejected_mask)
}

/// Overwrites `scratch`'s commitment vector with `w - c * s2` and checks `||LowBits||_inf`.
fn try_compute_w_minus_cs2(
    s2_chunks: &[[u8; codec::ETA_POLY_BYTES]],
    scratch: &mut SignScratch,
) -> bool {
    let parts = scratch.parts_mut();
    let mut rejected_mask: u32 = 0;
    // reason: `parts.commitment` and `s2_chunks` both have `codec::K` (4) rows.
    for (w_row, s2_chunk) in parts.commitment.iter_mut().zip(s2_chunks) {
        codec::unpack_eta(s2_chunk, parts.work);
        parts.work.ntt();
        parts.work.pointwise_mont_mul_assign(parts.c_hat);
        parts.work.inverse_ntt();
        w_row.sub_reduce_assign(parts.work);
        rejected_mask |= codec::low_bits_exceeds_norm_mask(w_row, codec::GAMMA2 - codec::BETA);
    }
    bittensor_timing::is_zero_u32(rejected_mask)
}

/// Records all 256 hint bits of one row into four 64-bit words without branches.
fn collect_row_hints(
    w_row: &Poly,
    ct0_row: &Poly,
    row_words: &mut [u64; HINT_WORDS_PER_ROW],
    hint_count: &mut usize,
) {
    let (w_chunks, _) = w_row.coefficients().as_chunks::<64>();
    let (ct0_chunks, _) = ct0_row.coefficients().as_chunks::<64>();
    // reason: `row_words`, `w_chunks`, and `ct0_chunks` each hold `HINT_WORDS_PER_ROW` (4) groups.
    for ((word_slot, w_chunk), ct0_chunk) in row_words.iter_mut().zip(w_chunks).zip(ct0_chunks) {
        let mut word: u64 = 0;
        let mut bit_index: u32 = 0;
        // reason: both `w_chunk` and `ct0_chunk` have 64 coefficients.
        for (&w_cs2, &ct0) in w_chunk.iter().zip(ct0_chunk) {
            let hint = codec::high_bits_differ(w_cs2, w_cs2.wrapping_add(ct0));
            word |= u64::from(hint).wrapping_shl(bit_index);
            *hint_count = hint_count.wrapping_add(usize::from(hint));
            bit_index = bit_index.wrapping_add(1);
        }
        *word_slot = word;
    }
}

/// Appends the set bit indices of `raw_word` (offset by `word_base`) into `positions`.
fn emit_word_hints(
    raw_word: u64,
    word_base: u8,
    written: &mut usize,
    positions: &mut [u8; codec::OMEGA],
) {
    let mut remaining = raw_word;
    // Bound: each iteration clears the lowest set bit, at most 64 iterations per word.
    while remaining != 0 {
        let [bit_byte, ..] = remaining.trailing_zeros().to_le_bytes();
        if let Some(slot) = positions.get_mut(*written) {
            *slot = word_base.wrapping_add(bit_byte);
        }
        *written = written.wrapping_add(1);
        remaining &= remaining.wrapping_sub(1);
    }
}

/// Computes `c * t0`, checks `||c * t0||_inf < gamma2` and total hint weight `<= omega`, and
/// encodes the 84-byte hint vector `h`.
fn try_compute_hints(
    t0_chunks: &[[u8; field::T0_POLY_BYTES]],
    scratch: &mut SignScratch,
    output_hints: &mut [u8; codec::HINT_BYTES],
) -> bool {
    let parts = scratch.parts_mut();
    let mut bitset = Zeroizing::new(HintBits::ZERO);
    let (row_word_groups, _) = bitset.words.as_chunks_mut::<HINT_WORDS_PER_ROW>();
    let mut rejected_mask: u32 = 0;
    let mut hint_count: usize = 0;
    // reason: `parts.commitment`, `t0_chunks`, and `row_word_groups` all have `codec::K` (4) rows.
    for ((w_row, t0_chunk), row_words) in
        parts.commitment.iter().zip(t0_chunks).zip(row_word_groups.iter_mut())
    {
        pack::unpack_t0(t0_chunk, parts.work);
        parts.work.ntt();
        parts.work.pointwise_mont_mul_assign(parts.c_hat);
        parts.work.inverse_ntt();
        rejected_mask |= parts.work.exceeds_norm_mask(codec::GAMMA2);
        collect_row_hints(w_row, parts.work, row_words, &mut hint_count);
    }
    let count_i32 = crate::cast::truncate_usize_to_u32(hint_count).cast_signed();
    rejected_mask |= (OMEGA_I32.wrapping_sub(count_i32) >> field::SIGN_SHIFT).cast_unsigned();
    if !bittensor_timing::is_zero_u32(rejected_mask) {
        return false;
    }
    output_hints.fill(0);
    let Some((positions, ends)) = output_hints.split_first_chunk_mut::<{ codec::OMEGA }>() else {
        return false;
    };
    let mut written: usize = 0;
    // reason: `row_word_groups` and `ends` both have `codec::K` (4) rows.
    for (row_words, end_slot) in row_word_groups.iter().zip(ends.iter_mut()) {
        let mut word_base: u8 = 0;
        for &raw_word in row_words {
            emit_word_hints(raw_word, word_base, &mut written, positions);
            word_base = word_base.wrapping_add(64);
        }
        let [end_byte, ..] = written.to_le_bytes();
        *end_slot = end_byte;
    }
    true
}
