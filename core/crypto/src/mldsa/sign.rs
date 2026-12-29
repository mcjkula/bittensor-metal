//! FIPS 204 ML-DSA-65 signing (`Sign_internal`) with column-outer streamed `ExpandA`, early
//! norm-check rejection ordering, constant-time hint bitset staging, and `8,192`-byte peak
//! scratch memory.

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, Zeroizing};

use crate::hash::keccak::Shake256;
use crate::mldsa::poly::Poly;
use crate::mldsa::sample::{self, PolyWrite};
use crate::mldsa::{self, SignError, SignScratch, field, pack};
use crate::wipe::{self, SecretBytes};

/// Bytes of `rho` or `K` inside an encoded secret key.
const SEED_32_BYTES: usize = 32;

/// Bytes of the secret masking seed `rho_prime_prime = SHAKE256(K || rnd || mu, 64)`.
const RHO_PP_BYTES: usize = 64;

/// Byte offset of `tr` inside an encoded secret key (`rho (32) || K (32)`).
const TR_OFFSET: usize = SEED_32_BYTES + SEED_32_BYTES;

/// Bytes of the packed `s1 || s2` region inside an encoded secret key (`(5 + 6) * 128 = 1,408`).
const SECRET_ETA_BYTES: usize = (field::RANK_L + field::K) * field::ETA_POLY_BYTES;

/// Bytes of the packed `z` vector inside a signature (`5 * 640 = 3,200`).
const SIG_Z_BYTES: usize = field::RANK_L * field::Z_POLY_BYTES;

/// Maximum starting counter `kappa` so `kappa + col` stays within `u16` for `col < L = 5`.
const MAX_KAPPA: u16 = u16::MAX - 5;

/// Deterministic signing randomness (`rnd = [0; 32]`).
const DETERMINISTIC_RND: [u8; mldsa::RND_BYTES] = [0; mldsa::RND_BYTES];

/// Words of stack below [`for_mu`]'s frame cleared by [`bittensor_timing::wipe_stack`] on exit.
const SIGN_STACK_WORDS: usize = 640;

/// 64-bit bitset words per polynomial row (`256 / 64 = 4`).
const HINT_WORDS_PER_ROW: usize = field::N / 64;

/// Total 64-bit words in the `K`-row secret hint bitset (`6 * 4 = 24`, 192 bytes).
const HINT_BITSET_WORDS: usize = field::K * HINT_WORDS_PER_ROW;

/// Maximum hint weight `omega` as signed `i32` for branchless comparison.
const OMEGA_I32: i32 = crate::cast::truncate_usize_to_u32(field::OMEGA).cast_signed();

/// Secret 192-byte hint bitset (`K = 6` rows of four 64-bit words), wiped via [`wipe::u64s`].
struct HintBits {
    /// Four 64-bit words per row (`K * 4 = 24` words).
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

/// Borrowed slices of a validated 4,032-byte ML-DSA-65 secret key.
struct SecretKeyParts<'key> {
    /// Public matrix seed `rho`.
    rho: &'key [u8; SEED_32_BYTES],
    /// Secret signing key `K`.
    cap_k: &'key [u8; SEED_32_BYTES],
    /// Packed `s1` (`L * 128` bytes).
    s1: &'key [[u8; field::ETA_POLY_BYTES]],
    /// Packed `s2` (`K * 128` bytes).
    s2: &'key [[u8; field::ETA_POLY_BYTES]],
    /// Packed `t0` (`K * 416` bytes).
    t0: &'key [[u8; field::T0_POLY_BYTES]],
}

/// Parses and validates `secret_key` slices without copying secret bytes.
fn parse_secret_key(
    secret_key: &[u8; mldsa::SECRET_KEY_BYTES],
) -> Result<SecretKeyParts<'_>, SignError> {
    let Some((rho, rest)) = secret_key.split_first_chunk::<SEED_32_BYTES>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((cap_k, rest)) = rest.split_first_chunk::<SEED_32_BYTES>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((_, rest)) = rest.split_first_chunk::<{ mldsa::TR_BYTES }>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((eta_region, t0_bytes)) = rest.split_at_checked(SECRET_ETA_BYTES) else {
        return Err(SignError::InvalidSecretKey);
    };
    if !pack::validate_eta_bytes(eta_region) {
        return Err(SignError::InvalidSecretKey);
    }
    let Some((s1_bytes, s2_bytes)) =
        eta_region.split_at_checked(field::RANK_L * field::ETA_POLY_BYTES)
    else {
        return Err(SignError::InvalidSecretKey);
    };
    let (s1, _) = s1_bytes.as_chunks::<{ field::ETA_POLY_BYTES }>();
    let (s2, _) = s2_bytes.as_chunks::<{ field::ETA_POLY_BYTES }>();
    let (t0, _) = t0_bytes.as_chunks::<{ field::T0_POLY_BYTES }>();
    Ok(SecretKeyParts { rho, cap_k, s1, s2, t0 })
}

/// Signs `message` under pure-mode `context` with caller-supplied randomness `rnd`.
pub(crate) fn with_context(
    secret_key: &[u8; mldsa::SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    rnd: &[u8; mldsa::RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; mldsa::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let mut tr = [0_u8; mldsa::TR_BYTES];
    copy_secret_tr(secret_key, &mut tr);
    let mut mu = [0_u8; mldsa::MU_BYTES];
    if mldsa::compute_mu(&tr, context, message, &mut mu).is_err() {
        wipe::bytes(output_signature);
        return Err(SignError::ContextTooLong);
    }
    for_mu(secret_key, &mu, rnd, scratch, output_signature)
}

/// Signs `message` deterministically (`rnd = [0; 32]`) under pure-mode `context`.
pub(crate) fn deterministic(
    secret_key: &[u8; mldsa::SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; mldsa::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    with_context(secret_key, context, message, &DETERMINISTIC_RND, scratch, output_signature)
}

/// Signs precomputed message representative `mu` with randomness `rnd`. Wipes `scratch` and dead
/// stack frames before returning.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub(crate) fn for_mu(
    secret_key: &[u8; mldsa::SECRET_KEY_BYTES],
    mu: &[u8; mldsa::MU_BYTES],
    rnd: &[u8; mldsa::RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; mldsa::SIGNATURE_BYTES],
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

/// Core signing rejection loop running inside the DIT guard.
fn reject_loop(
    secret_key: &[u8; mldsa::SECRET_KEY_BYTES],
    mu: &[u8; mldsa::MU_BYTES],
    rnd: &[u8; mldsa::RND_BYTES],
    scratch: &mut SignScratch,
    output_signature: &mut [u8; mldsa::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    let parts = parse_secret_key(secret_key)?;
    let mut rho_pp = Zeroizing::new(SecretBytes::<RHO_PP_BYTES>::ZERO);
    {
        let mut xof = Zeroizing::new(Shake256::EMPTY);
        xof.update(parts.cap_k);
        xof.update(rnd);
        xof.update(mu);
        let mut reader = Zeroizing::new(xof.reader());
        reader.squeeze(rho_pp.expose_secret_mut());
    }

    let Some((output_c_tilde, after_c)) =
        output_signature.split_first_chunk_mut::<{ field::C_TILDE_BYTES }>()
    else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some((sig_z_bytes, sig_hints_slice)) = after_c.split_at_mut_checked(SIG_Z_BYTES) else {
        return Err(SignError::InvalidSecretKey);
    };
    let Some(output_hints) = sig_hints_slice.first_chunk_mut::<{ field::HINT_BYTES }>() else {
        return Err(SignError::InvalidSecretKey);
    };
    let (output_z, _) = sig_z_bytes.as_chunks_mut::<{ field::Z_POLY_BYTES }>();

    let mut kappa: u16 = 0;
    let step = u16::try_from(field::RANK_L).unwrap_or(5);
    // Bound: `kappa` starts at 0 and advances by `L = 5` on every rejection; `MAX_KAPPA` bounds
    // the loop to at most 13,107 attempts.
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

/// Computes `w = A * y` using column-outer streamed `ExpandA`, hashes `c_tilde = H(mu || w1)`,
/// and samples `c_hat = NTT(SampleInBall(c_tilde))`.
// reason: keeps `Shake256` (344 B), `w1_row` (192 B), and `KeccakReader` (204 B) off
// `reject_loop`'s stack frame while `try_compute_z` and `try_compute_hints` run on Cortex-M33.
#[inline(never)]
fn compute_commitment_and_challenge(
    rho: &[u8; SEED_32_BYTES],
    rho_pp: &[u8; RHO_PP_BYTES],
    mu: &[u8; mldsa::MU_BYTES],
    kappa: u16,
    scratch: &mut SignScratch,
    output_c_tilde: &mut [u8; field::C_TILDE_BYTES],
) {
    let parts = scratch.parts_mut();
    for col_index in 0..field::RANK_L {
        let col_u16 = u16::try_from(col_index).unwrap_or(0);
        let col_u8 = u8::try_from(col_index).unwrap_or(0);
        // reason: `kappa + col_u16` fits `u16` because `kappa <= MAX_KAPPA`.
        sample::expand_mask_poly(rho_pp, kappa.wrapping_add(col_u16), parts.work);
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
    let mut w1_row = Zeroizing::new(SecretBytes::<{ field::W1_POLY_BYTES }>::ZERO);
    for w_row in parts.commitment.iter_mut() {
        w_row.inverse_ntt();
        pack::w1_from_high_bits(w_row, w1_row.expose_secret_mut());
        xof.update(w1_row.expose_secret());
    }
    let mut reader = Zeroizing::new(xof.reader());
    reader.squeeze(output_c_tilde);
    sample::in_ball_unbounded(output_c_tilde, parts.c_hat);
    parts.c_hat.ntt();
}

/// Computes `z = y + c * s1`, packs `z` into `output_z`, and returns `true` iff
/// `||z||_inf < gamma1 - beta` (checked before computing `c * s2` or `c * t0`).
fn try_compute_z(
    rho_pp: &[u8; RHO_PP_BYTES],
    kappa: u16,
    s1_chunks: &[[u8; field::ETA_POLY_BYTES]],
    scratch: &mut SignScratch,
    output_z: &mut [[u8; field::Z_POLY_BYTES]],
) -> bool {
    let parts = scratch.parts_mut();
    let mut rejected_mask: u32 = 0;
    let mut col_u16: u16 = 0;
    // reason: both slices hold `L = 5` polynomial chunks.
    for (s1_chunk, z_out) in s1_chunks.iter().zip(output_z) {
        pack::unpack_eta(s1_chunk, parts.work);
        parts.work.ntt();
        parts.work.pointwise_mont_mul_assign(parts.c_hat);
        parts.work.inverse_ntt();
        // reason: `kappa + col_u16` fits `u16` because `kappa <= MAX_KAPPA`.
        rejected_mask |= sample::expand_mask_add_check_pack(
            rho_pp,
            kappa.wrapping_add(col_u16),
            parts.work,
            field::GAMMA1 - field::BETA,
            z_out,
        );
        col_u16 = col_u16.wrapping_add(1);
    }
    bittensor_timing::is_zero_u32(rejected_mask)
}

/// Overwrites `scratch`'s commitment vector in place with `w - c * s2` and returns `true` iff
/// `||LowBits(w - c * s2)||_inf < gamma2 - beta` (checked before computing `c * t0`).
fn try_compute_w_minus_cs2(
    s2_chunks: &[[u8; field::ETA_POLY_BYTES]],
    scratch: &mut SignScratch,
) -> bool {
    let parts = scratch.parts_mut();
    let mut rejected_mask: u32 = 0;
    // reason: `commitment` and `s2_chunks` both hold `K = 6` polynomials.
    for (w_row, s2_chunk) in parts.commitment.iter_mut().zip(s2_chunks) {
        pack::unpack_eta(s2_chunk, parts.work);
        parts.work.ntt();
        parts.work.pointwise_mont_mul_assign(parts.c_hat);
        parts.work.inverse_ntt();
        w_row.sub_reduce_assign(parts.work);
        rejected_mask |= w_row.low_bits_exceeds_norm_mask(field::GAMMA2 - field::BETA);
    }
    bittensor_timing::is_zero_u32(rejected_mask)
}

/// Records all 256 hint bits of one row into four 64-bit words without secret-dependent branches,
/// adding the row's hint count into `hint_count`.
fn collect_row_hints(
    w_row: &Poly,
    ct0_row: &Poly,
    row_words: &mut [u64; HINT_WORDS_PER_ROW],
    hint_count: &mut usize,
) {
    let (w_chunks, _) = w_row.coefficients().as_chunks::<64>();
    let (ct0_chunks, _) = ct0_row.coefficients().as_chunks::<64>();
    // reason: 256 coefficients split into 4 chunks of 64 matching `row_words`.
    for ((word_slot, w_chunk), ct0_chunk) in row_words.iter_mut().zip(w_chunks).zip(ct0_chunks) {
        let mut word: u64 = 0;
        let mut bit_index: u32 = 0;
        // reason: both chunks hold 64 coefficients by their type.
        for (&w_cs2, &ct0) in w_chunk.iter().zip(ct0_chunk) {
            // reason: `w_cs2` and `ct0` are in `(-q, q)`, so their sum stays within `(-2q, 2q)`.
            let hint = field::high_bits_differ(w_cs2, w_cs2.wrapping_add(ct0));
            word |= u64::from(hint).wrapping_shl(bit_index);
            // reason: `hint` is 0 or 1 across at most `K * N = 1,536` coefficients.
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
    positions: &mut [u8; field::OMEGA],
) {
    let mut remaining = raw_word;
    // Bound: each iteration clears the lowest set bit, at most 64 iterations per word.
    while remaining != 0 {
        let [bit_byte, ..] = remaining.trailing_zeros().to_le_bytes();
        if let Some(position_slot) = positions.get_mut(*written) {
            *position_slot = word_base.wrapping_add(bit_byte);
        }
        *written = written.wrapping_add(1);
        remaining &= remaining.wrapping_sub(1);
    }
}

/// Encodes an accepted (now public) `HintBits` bitset into FIPS 204 sparse hint format.
fn emit_hint_positions(hint_bits: &HintBits, output_hints: &mut [u8; field::HINT_BYTES]) {
    output_hints.fill(0);
    let Some((positions, ends)) = output_hints.split_first_chunk_mut::<{ field::OMEGA }>() else {
        return;
    };
    let mut written: usize = 0;
    let (row_bitsets, _) = hint_bits.words.as_chunks::<HINT_WORDS_PER_ROW>();
    // reason: `row_bitsets` and `ends` both have length `K = 6`.
    for (row_words, end_slot) in row_bitsets.iter().zip(ends) {
        let mut word_base: u8 = 0;
        for &raw_word in row_words {
            emit_word_hints(raw_word, word_base, &mut written, positions);
            word_base = word_base.wrapping_add(64);
        }
        *end_slot = u8::try_from(written).unwrap_or(u8::MAX);
    }
}

/// Computes `c * t0`, checks `||c * t0||_inf < gamma2` and hint weight `<= omega` without
/// secret-dependent branches, and encodes sparse hints into `output_hints` only after acceptance.
// reason: keeps the 192-byte `HintBits` bitset off `reject_loop`'s peak stack during commitment
// hashing on Cortex-M33.
#[inline(never)]
fn try_compute_hints(
    t0_chunks: &[[u8; field::T0_POLY_BYTES]],
    scratch: &mut SignScratch,
    output_hints: &mut [u8; field::HINT_BYTES],
) -> bool {
    let parts = scratch.parts_mut();
    let mut hint_bits = Zeroizing::new(HintBits::ZERO);
    let mut hint_count: usize = 0;
    let mut rejected_mask: u32 = 0;
    let (row_bitsets, _) = hint_bits.words.as_chunks_mut::<HINT_WORDS_PER_ROW>();
    // reason: `commitment`, `t0_chunks`, and `row_bitsets` all have length `K = 6`.
    for ((w_row, t0_chunk), row_words) in
        parts.commitment.iter().zip(t0_chunks).zip(row_bitsets.iter_mut())
    {
        pack::unpack_t0(t0_chunk, parts.work);
        parts.work.ntt();
        parts.work.pointwise_mont_mul_assign(parts.c_hat);
        parts.work.inverse_ntt();
        rejected_mask |= parts.work.exceeds_norm_mask(field::GAMMA2);
        collect_row_hints(w_row, parts.work, row_words, &mut hint_count);
    }
    let count_i32 = crate::cast::truncate_usize_to_u32(hint_count).cast_signed();
    // reason: `count_i32` is in `[0, 1536]`, so `OMEGA_I32 - count_i32 < 0` iff `hint_count > 55`.
    rejected_mask |= (OMEGA_I32.wrapping_sub(count_i32) >> 31_u32).cast_unsigned();
    if !bittensor_timing::is_zero_u32(rejected_mask) {
        return false;
    }
    emit_hint_positions(&hint_bits, output_hints);
    true
}

/// Verifies `s1` and `s2` nibble bounds of an encoded 4,032-byte secret key.
pub(crate) fn validate_secret_key_bytes(secret_key: &[u8; mldsa::SECRET_KEY_BYTES]) -> bool {
    parse_secret_key(secret_key).is_ok()
}

/// Copies the 64-byte `tr` field (`secret_key[64..128]`) into `output`.
pub(crate) fn copy_secret_tr(
    secret_key: &[u8; mldsa::SECRET_KEY_BYTES],
    output: &mut [u8; mldsa::TR_BYTES],
) {
    if let Some((_, after_seeds)) = secret_key.split_first_chunk::<TR_OFFSET>()
        && let Some(tr) = after_seeds.first_chunk::<{ mldsa::TR_BYTES }>()
    {
        *output = *tr;
    }
}
