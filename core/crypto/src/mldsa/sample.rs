//! Pseudorandom polynomial sampling for FIPS 204 ML-DSA-65 (`ExpandA` / `RejNTTPoly`,
//! `ExpandS` / `RejBoundedPoly`, `ExpandMask`, and `SampleInBall`) directly over `[u64; 25]`
//! Keccak sponges, including Subtensor's consensus-bounded verification samplers (`<= 894` XOF
//! bytes for `RejNTTPoly`, `<= 221` XOF bytes for `SampleInBall`).

use core::slice;

use zeroize::{Zeroize, Zeroizing};

use crate::hash::keccak;
use crate::mldsa::poly::Poly;
use crate::mldsa::{field, pack};
use crate::wipe;

/// Subtensor consensus maximum logical SHAKE128 output bytes per `ExpandA` polynomial (`298 * 3`).
pub(crate) const REJ_NTT_MAX_BYTES: usize = 894;

/// Maximum 3-byte draws in bounded `RejNTTPoly` (`894 / 3 = 298`).
pub(crate) const REJ_NTT_MAX_DRAWS: usize = REJ_NTT_MAX_BYTES / THREE_BYTES;

/// Subtensor consensus maximum logical SHAKE256 output bytes for `SampleInBall`, including the
/// initial 8 sign bytes.
pub(crate) const SAMPLE_IN_BALL_MAX_BYTES: usize = 221;

/// Maximum index-candidate bytes in bounded `SampleInBall` (`221 - 8 = 213`).
pub(crate) const SAMPLE_IN_BALL_MAX_INDEX_BYTES: usize = SAMPLE_IN_BALL_MAX_BYTES - SIGN_BYTES;

/// Bytes of a public matrix seed `rho`.
pub(crate) const RHO_BYTES: usize = 32;

/// Bytes of a secret expansion seed `rho_prime` or `rho_prime_prime`.
pub(crate) const SEED_64_BYTES: usize = 64;

/// Bytes per candidate in `CoeffFromThreeBytes`.
const THREE_BYTES: usize = 3;

/// Initial sign-bit bytes squeezed by `SampleInBall`.
const SIGN_BYTES: usize = 8;

/// Bytes in one 64-bit Keccak lane.
pub(crate) const LANE_BYTES: usize = size_of::<u64>();

/// Rate of SHAKE128 in 64-bit lanes (`168 / 8 = 21`).
pub(crate) const SHAKE128_RATE_LANES: usize = keccak::RATE_SHAKE128 / LANE_BYTES;

/// Rate of SHAKE256 in 64-bit lanes (`136 / 8 = 17`).
pub(crate) const SHAKE256_RATE_LANES: usize = keccak::RATE_256 / LANE_BYTES;

/// FIPS 202 SHAKE domain-separation suffix byte (`0x1F`).
pub(crate) const SHAKE_SUFFIX: u8 = 0x1F;

/// Final Keccak padding bit (`0x80` in the top byte of the last rate lane).
pub(crate) const KECCAK_FINAL_LANE_BIT: u64 = 1_u64 << 63_u32;

/// Bit mask for a 23-bit `CoeffFromThreeBytes` candidate.
const MASK_23: u64 = 0x007F_FFFF;

/// Bit mask for a 20-bit `ExpandMask` candidate.
const MASK_20: u64 = 0x000F_FFFF;

/// Bits in one 64-bit Keccak lane.
pub(crate) const LANE_BITS: u32 = u64::BITS;

/// Bytes in one 64-bit Keccak lane as `u32` for shift calculations.
const LANE_BYTES_U32: u32 = 8;

/// Nibbles in one 64-bit Keccak lane (`64 / 4 = 16`).
pub(crate) const LANE_NIBBLES: u32 = LANE_BITS / 4;

/// Bits per `ExpandMask` coefficient (`gamma1 = 2^19`, range `[-2^19 + 1, 2^19]`).
const MASK_COEFF_BITS: u32 = 20;

/// Bits per pair of `ExpandMask` coefficients (`2 * 20 = 40`).
const MASK_PAIR_BITS: u32 = 2 * MASK_COEFF_BITS;

/// Coefficient pairs per `ExpandMask` polynomial (`256 / 2 = 128`).
const MASK_PAIRS: usize = field::N / 2;

/// Candidates extracted from three 64-bit SHAKE128 lanes (`24 / 3 = 8`).
const NTT_OCT_COEFFS: usize = 8;

/// Exclusive upper bound on accepted nibbles for `eta = 4` (`0..=8` maps to `4..-4`).
const MAX_ETA4_EXCLUSIVE: u8 = 9;

/// Mask for the low nibble of a byte.
pub(crate) const LOW_NIBBLE_MASK: u8 = 0x0F;

const _: () = assert!(
    REJ_NTT_MAX_BYTES == REJ_NTT_MAX_DRAWS * THREE_BYTES
        && SHAKE128_RATE_LANES * LANE_BYTES == keccak::RATE_SHAKE128
        && SHAKE128_RATE_LANES.is_multiple_of(3)
        && SHAKE256_RATE_LANES * LANE_BYTES == keccak::RATE_256,
    "Keccak rates and consensus draw budgets align with 64-bit lanes"
);

/// Controls whether a fused sampler overwrites or accumulates into its destination polynomial.
#[derive(Clone, Copy)]
pub(crate) enum PolyWrite {
    /// Overwrites each destination coefficient (`dst = term`).
    Assign,
    /// Accumulates into each destination coefficient (`dst += term`).
    AddAssign,
}

/// Zero-copy source of little-endian Keccak rate blocks (`21` lanes for SHAKE128, `17` lanes for
/// SHAKE256) so tests can exercise exact consensus budget boundaries without copying.
pub(crate) trait BlockSource {
    /// Advances the source to the next rate block.
    fn advance(&mut self);

    /// Borrows the current rate block's little-endian 64-bit lanes.
    fn block(&self) -> &[u64];
}

/// Secret 25-lane Keccak state wiped through [`wipe::u64s`] when wrapped in [`Zeroizing`].
pub(crate) struct SecretLanes {
    /// The 25 little-endian 64-bit Keccak lanes.
    lanes: [u64; keccak::LANES],
}

impl SecretLanes {
    /// An all-zero Keccak state.
    pub(crate) const ZERO: Self = Self { lanes: [0_u64; keccak::LANES] };

    /// Borrows the 25 Keccak lanes.
    pub(crate) const fn lanes(&self) -> &[u64; keccak::LANES] {
        &self.lanes
    }

    /// Borrows the 25 Keccak lanes mutably.
    pub(crate) const fn lanes_mut(&mut self) -> &mut [u64; keccak::LANES] {
        &mut self.lanes
    }
}

impl Zeroize for SecretLanes {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.lanes);
    }
}

/// Direct public SHAKE128 sponge over `[u64; 25]` using [`keccak::permute_public`].
struct PublicShake128 {
    /// The 25 little-endian 64-bit Keccak lanes.
    lanes: [u64; keccak::LANES],
}

impl PublicShake128 {
    /// Initializes a padded SHAKE128 sponge for `rho || [col, row]` (`34` bytes `< 168`).
    fn from_rho(rho: &[u8; RHO_BYTES], col: u8, row: u8) -> Self {
        let mut lanes = [0_u64; keccak::LANES];
        let (rho_words, _) = rho.as_chunks::<LANE_BYTES>();
        // reason: `rho` is 32 bytes (4 lanes), which fits within the first 4 of 25 Keccak lanes.
        for (lane, &word) in lanes.iter_mut().zip(rho_words) {
            *lane = u64::from_le_bytes(word);
        }
        lanes[4] = u64::from_le_bytes([col, row, SHAKE_SUFFIX, 0, 0, 0, 0, 0]);
        lanes[SHAKE128_RATE_LANES - 1] |= KECCAK_FINAL_LANE_BIT;
        Self { lanes }
    }
}

impl BlockSource for PublicShake128 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn advance(&mut self) {
        keccak::permute_public(&mut self.lanes);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn block(&self) -> &[u64] {
        &self.lanes[..SHAKE128_RATE_LANES]
    }
}

/// Direct public SHAKE256 sponge over `[u64; 25]` using [`keccak::permute_public`].
struct PublicShake256 {
    /// The 25 little-endian 64-bit Keccak lanes.
    lanes: [u64; keccak::LANES],
}

impl PublicShake256 {
    /// Initializes a padded SHAKE256 sponge for `c_tilde` (`48` bytes `< 136`).
    fn from_c_tilde(c_tilde: &[u8; field::C_TILDE_BYTES]) -> Self {
        let mut lanes = [0_u64; keccak::LANES];
        load_c_tilde_lanes(c_tilde, &mut lanes);
        Self { lanes }
    }
}

impl BlockSource for PublicShake256 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn advance(&mut self) {
        keccak::permute_public(&mut self.lanes);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn block(&self) -> &[u64] {
        &self.lanes[..SHAKE256_RATE_LANES]
    }
}

/// Direct secret SHAKE256 sponge wrapped in [`Zeroizing`] using [`keccak::permute_secret`].
struct SecretShake256 {
    /// Zeroized 25-lane Keccak state.
    state: Zeroizing<SecretLanes>,
}

impl SecretShake256 {
    /// Initializes a padded secret SHAKE256 sponge for `c_tilde` (`48` bytes `< 136`).
    fn from_c_tilde(c_tilde: &[u8; field::C_TILDE_BYTES]) -> Self {
        let mut state = Zeroizing::new(SecretLanes::ZERO);
        load_c_tilde_lanes(c_tilde, &mut state.lanes);
        Self { state }
    }
}

impl BlockSource for SecretShake256 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn advance(&mut self) {
        keccak::permute_secret(&mut self.state.lanes);
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn block(&self) -> &[u64] {
        &self.state.lanes[..SHAKE256_RATE_LANES]
    }
}

/// Loads `c_tilde` (`48` bytes = 6 lanes) and SHAKE256 padding into zeroed `lanes`.
fn load_c_tilde_lanes(c_tilde: &[u8; field::C_TILDE_BYTES], lanes: &mut [u64; keccak::LANES]) {
    let (words, _) = c_tilde.as_chunks::<LANE_BYTES>();
    // reason: `c_tilde` is 48 bytes (6 lanes), fitting in the leading 6 of 25 Keccak lanes.
    for (lane, &word) in lanes.iter_mut().zip(words) {
        *lane = u64::from_le_bytes(word);
    }
    lanes[6] = u64::from(SHAKE_SUFFIX);
    lanes[SHAKE256_RATE_LANES - 1] |= KECCAK_FINAL_LANE_BIT;
}

/// Loads `seed || nonce.to_le_bytes()` (`66` bytes `< 136`) and SHAKE256 padding into zeroed
/// `lanes`.
pub(crate) fn load_seed64_nonce_lanes(
    seed: &[u8; SEED_64_BYTES],
    nonce: u16,
    lanes: &mut [u64; keccak::LANES],
) {
    let (words, _) = seed.as_chunks::<LANE_BYTES>();
    // reason: `seed` is 64 bytes (8 lanes), fitting in the leading 8 of 25 Keccak lanes.
    for (lane, &word) in lanes.iter_mut().zip(words) {
        *lane = u64::from_le_bytes(word);
    }
    let [nonce_low, nonce_high] = nonce.to_le_bytes();
    lanes[8] = u64::from_le_bytes([nonce_low, nonce_high, SHAKE_SUFFIX, 0, 0, 0, 0, 0]);
    lanes[SHAKE256_RATE_LANES - 1] |= KECCAK_FINAL_LANE_BIT;
}

/// Extracts eight 23-bit `CoeffFromThreeBytes` candidates from three little-endian Keccak lanes.
const fn extract_ntt_oct(w0: u64, w1: u64, w2: u64) -> [i32; NTT_OCT_COEFFS] {
    [
        crate::cast::truncate_u64_to_u32(w0 & MASK_23).cast_signed(),
        crate::cast::truncate_u64_to_u32((w0 >> 24_u32) & MASK_23).cast_signed(),
        crate::cast::truncate_u64_to_u32(((w0 >> 48_u32) | (w1 << 16_u32)) & MASK_23).cast_signed(),
        crate::cast::truncate_u64_to_u32((w1 >> 8_u32) & MASK_23).cast_signed(),
        crate::cast::truncate_u64_to_u32((w1 >> 32_u32) & MASK_23).cast_signed(),
        crate::cast::truncate_u64_to_u32(((w1 >> 56_u32) | (w2 << 8_u32)) & MASK_23).cast_signed(),
        crate::cast::truncate_u64_to_u32((w2 >> 16_u32) & MASK_23).cast_signed(),
        crate::cast::truncate_u64_to_u32((w2 >> 40_u32) & MASK_23).cast_signed(),
    ]
}

/// Feeds one 8-candidate oct into `accept`, returning `Some(true)` once 256 coefficients are
/// filled, `Some(false)` on budget exhaustion, or `None` to continue.
fn absorb_ntt_oct<F: FnMut(i32)>(
    oct: &[i32; NTT_OCT_COEFFS],
    accepted: &mut usize,
    remaining_draws: &mut usize,
    accept: &mut F,
) -> Option<bool> {
    for &candidate in oct {
        if *remaining_draws == 0 {
            return Some(false);
        }
        *remaining_draws = remaining_draws.saturating_sub(1);
        if candidate < field::MODULUS {
            accept(candidate);
            *accepted = accepted.wrapping_add(1);
            if *accepted == field::N {
                return Some(true);
            }
        }
    }
    None
}

/// Unified `RejNTTPoly` stream consuming at most `max_draws` 3-byte candidates from `source` and
/// passing each accepted coefficient (`< q`) to `accept`. Returns `false` on budget exhaustion.
pub(crate) fn rej_ntt_stream<S: BlockSource, F: FnMut(i32)>(
    source: &mut S,
    max_draws: usize,
    mut accept: F,
) -> bool {
    let mut accepted: usize = 0;
    let mut remaining_draws = max_draws;
    // Bound: bounded verification caps `remaining_draws` at `REJ_NTT_MAX_DRAWS = 298` (at most 6
    // blocks); unbounded callers follow FIPS 204 (`< 10^-3` reject probability per triple).
    while accepted < field::N {
        if remaining_draws == 0 {
            return false;
        }
        source.advance();
        let (triples, _) = source.block().as_chunks::<3>();
        for &[w0, w1, w2] in triples {
            let oct = extract_ntt_oct(w0, w1, w2);
            if let Some(done) =
                absorb_ntt_oct(&oct, &mut accepted, &mut remaining_draws, &mut accept)
            {
                return done;
            }
        }
    }
    true
}

/// Streams `A_hat[row][col]` from `source`, multiplying by `factor` and assigning or accumulating
/// into `output` without a scratch polynomial.
fn rej_ntt_mul_from_source<S: BlockSource>(
    source: &mut S,
    max_draws: usize,
    factor: &Poly,
    write_mode: PolyWrite,
    output: &mut Poly,
) -> bool {
    let keep_mask: i32 = match write_mode {
        PolyWrite::Assign => 0_i32,
        PolyWrite::AddAssign => -1_i32,
    };
    // reason: both polynomials hold `N = 256` coefficients by their type.
    let mut pairs = output.coefficients_mut().iter_mut().zip(factor.coefficients());
    rej_ntt_stream(source, max_draws, |coeff| {
        if let Some((slot, &rhs)) = pairs.next() {
            // reason: at most 6 Montgomery products in `(-q, q)` are summed, staying in `(-6q, 6q)`.
            *slot = (*slot & keep_mask).wrapping_add(field::montgomery_multiply(coeff, rhs));
        }
    })
}

/// Streams `A_hat[row][col]` (FIPS 204 Algorithm 30, unbounded) directly from a public SHAKE128
/// sponge, multiplying by `factor` and assigning (`col == 0`) or accumulating (`col > 0`) into
/// `output`.
// reason: stack-frame barrier keeping the 200-byte SHAKE128 sponge out of keygen and sign loop
// frames.
#[inline(never)]
pub(crate) fn rej_ntt_poly_unbounded_mul(
    rho: &[u8; RHO_BYTES],
    col: u8,
    row: u8,
    factor: &Poly,
    write_mode: PolyWrite,
    output: &mut Poly,
) {
    let mut sponge = PublicShake128::from_rho(rho, col, row);
    let _ = rej_ntt_mul_from_source(&mut sponge, usize::MAX, factor, write_mode, output);
}

/// Streams `A_hat[row][col]` under Subtensor's consensus bound (`<= 894` logical SHAKE128 bytes =
/// 298 draws) and accumulates `A_hat[row][col] * factor` into `output`, returning `false` on
/// exhaustion.
// reason: stack-frame barrier keeping the 200-byte SHAKE128 sponge out of verify's frame.
#[inline(never)]
pub(crate) fn rej_ntt_poly_bounded_mul_add(
    rho: &[u8; RHO_BYTES],
    col: u8,
    row: u8,
    factor: &Poly,
    output: &mut Poly,
) -> bool {
    let mut sponge = PublicShake128::from_rho(rho, col, row);
    rej_ntt_mul_from_source(&mut sponge, REJ_NTT_MAX_DRAWS, factor, PolyWrite::AddAssign, output)
}

/// Consumes 16 nibbles from one Keccak lane, writing accepted pairs into `coeffs` and `packed`,
/// and returns `true` once all 128 pairs are filled.
fn absorb_eta_lane(
    raw_lane: u64,
    keep_mask: i32,
    pending_low: &mut Option<u8>,
    coeffs: &mut slice::IterMut<'_, [i32; 2]>,
    packed: &mut slice::IterMut<'_, u8>,
) -> bool {
    let mut lane = raw_lane;
    for _ in 0..LANE_NIBBLES {
        let [low_byte, ..] = lane.to_le_bytes();
        let nibble = low_byte & LOW_NIBBLE_MASK;
        lane >>= 4_u32;
        if nibble >= MAX_ETA4_EXCLUSIVE {
            continue;
        }
        let existing = *pending_low;
        let Some(low_nibble) = existing else {
            *pending_low = Some(nibble);
            continue;
        };
        *pending_low = None;
        if let (Some([first, second]), Some(packed_slot)) = (coeffs.next(), packed.next()) {
            // reason: nibbles lie in `[0, 8]`, so `4 - nibble` lies in `[-4, 4]`, and adding into
            // an `inverse_ntt()` coefficient in `(-q, q)` never wraps.
            *first =
                (*first & keep_mask).wrapping_add(field::ETA.wrapping_sub(i32::from(low_nibble)));
            *second =
                (*second & keep_mask).wrapping_add(field::ETA.wrapping_sub(i32::from(nibble)));
            *packed_slot = low_nibble | (nibble << 4_u32);
        }
        if coeffs.len() == 0 {
            return true;
        }
    }
    false
}

/// Samples one secret polynomial `s1[r]` or `s2[r]` with FIPS 204 Algorithm 31 (`RejBoundedPoly`,
/// `eta = 4`), packing accepted nibble pairs directly into `output_packed` while writing (`s1`) or
/// adding (`s2`) `4 - nibble` into `output_poly`.
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of keygen's frame.
#[inline(never)]
pub(crate) fn rej_bounded_poly_pack(
    rho_prime: &[u8; SEED_64_BYTES],
    nonce: u16,
    write_mode: PolyWrite,
    output_poly: &mut Poly,
    output_packed: &mut [u8; field::ETA_POLY_BYTES],
) {
    let keep_mask: i32 = match write_mode {
        PolyWrite::Assign => 0_i32,
        PolyWrite::AddAssign => -1_i32,
    };
    let mut state = Zeroizing::new(SecretLanes::ZERO);
    load_seed64_nonce_lanes(rho_prime, nonce, &mut state.lanes);
    let (coeff_pairs, _) = output_poly.coefficients_mut().as_chunks_mut::<2>();
    let mut coeffs = coeff_pairs.iter_mut();
    let mut packed = output_packed.iter_mut();
    let mut pending_low: Option<u8> = None;
    // Bound: none in FIPS 204. Each permutation yields 272 nibbles, each accepted with probability
    // 9/16, so 2-3 blocks fill all 256 coefficients in virtually every case.
    while coeffs.len() != 0 {
        keccak::permute_secret(&mut state.lanes);
        for &raw_lane in &state.lanes[..SHAKE256_RATE_LANES] {
            if absorb_eta_lane(raw_lane, keep_mask, &mut pending_low, &mut coeffs, &mut packed) {
                return;
            }
        }
    }
}

/// Streams the 128 coefficient pairs of FIPS 204 Algorithm 34 (`ExpandMask`, `gamma1 = 2^19`)
/// directly from a `Zeroizing` SHAKE256 sponge, passing each `[y0, y1]` pair to `consume`.
fn expand_mask_stream<F: FnMut(i32, i32)>(
    rho_prime_prime: &[u8; SEED_64_BYTES],
    nonce: u16,
    mut consume: F,
) {
    let mut state = Zeroizing::new(SecretLanes::ZERO);
    load_seed64_nonce_lanes(rho_prime_prime, nonce, &mut state.lanes);
    let mut lane_index = SHAKE256_RATE_LANES;
    let mut bits: u64 = 0;
    let mut avail: u32 = 0;
    for _ in 0..MASK_PAIRS {
        let pair_bits = if avail >= MASK_PAIR_BITS {
            let raw = bits;
            bits >>= MASK_PAIR_BITS;
            avail = avail.wrapping_sub(MASK_PAIR_BITS);
            raw
        } else {
            if lane_index == SHAKE256_RATE_LANES {
                keccak::permute_secret(&mut state.lanes);
                lane_index = 0;
            }
            let lane = state.lanes.get(lane_index).copied().unwrap_or(0);
            lane_index = lane_index.wrapping_add(1);
            let raw = bits | lane.wrapping_shl(avail);
            let need = MASK_PAIR_BITS.wrapping_sub(avail);
            bits = lane.wrapping_shr(need);
            avail = LANE_BITS.wrapping_sub(need);
            raw
        };
        let v0 = crate::cast::truncate_u64_to_u32(pair_bits & MASK_20).cast_signed();
        let v1 = crate::cast::truncate_u64_to_u32((pair_bits >> MASK_COEFF_BITS) & MASK_20)
            .cast_signed();
        // reason: `v0` and `v1` are in `[0, 2^20 - 1]`, so `GAMMA1 - v` is in `[-GAMMA1 + 1, GAMMA1]`.
        consume(field::GAMMA1.wrapping_sub(v0), field::GAMMA1.wrapping_sub(v1));
    }
}

/// Samples one masking polynomial `y[r]` with FIPS 204 Algorithm 34 (`ExpandMask`, `gamma1 = 2^19`)
/// directly from a `Zeroizing` SHAKE256 sponge.
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of signing's loop
// frame.
#[inline(never)]
pub(crate) fn expand_mask_poly(
    rho_prime_prime: &[u8; SEED_64_BYTES],
    nonce: u16,
    output: &mut Poly,
) {
    let (pairs, _) = output.coefficients_mut().as_chunks_mut::<2>();
    let mut pair_iter = pairs.iter_mut();
    expand_mask_stream(rho_prime_prime, nonce, |y0, y1| {
        if let Some(pair) = pair_iter.next() {
            *pair = [y0, y1];
        }
    });
}

/// Streams `y = ExpandMask(rho_prime_prime, nonce)`, computes `z = center_mod(y + cs1)`, packs
/// `z` into `output_z`, and returns a constant-time `u32` mask nonzero iff `||z||_inf >= bound`.
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of signing's loop
// frame.
#[inline(never)]
pub(crate) fn expand_mask_add_check_pack(
    rho_prime_prime: &[u8; SEED_64_BYTES],
    nonce: u16,
    cs1: &Poly,
    bound: i32,
    output_z: &mut [u8; field::Z_POLY_BYTES],
) -> u32 {
    let (cs1_pairs, _) = cs1.coefficients().as_chunks::<2>();
    let (z_chunks, _) = output_z.as_chunks_mut::<{ pack::Z_PAIR_BYTES }>();
    // reason: 128 coefficient pairs match 128 five-byte packed `z` chunks (640 bytes).
    let mut pair_iter = cs1_pairs.iter().zip(z_chunks.iter_mut());
    let mut rejected_mask: u32 = 0;
    expand_mask_stream(rho_prime_prime, nonce, |y0, y1| {
        if let Some((&[cs0, cs1_coeff], z_chunk)) = pair_iter.next() {
            // reason: `y` is in `[-GAMMA1 + 1, GAMMA1]` and `c * s1` is in `(-q, q)`.
            let z0 = field::center_mod(y0.wrapping_add(cs0));
            let z1 = field::center_mod(y1.wrapping_add(cs1_coeff));
            rejected_mask |= field::centered_exceeds_norm_mask(z0, bound);
            rejected_mask |= field::centered_exceeds_norm_mask(z1, bound);
            *z_chunk = pack::z_pair(z0, z1);
        }
    });
    rejected_mask
}

/// Samples the sparse challenge polynomial `c` (FIPS 204 Algorithm 29, `tau = 49`) for signing
/// using a `Zeroizing` secret SHAKE256 sponge so rejected signing attempts leave no stack residue.
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of signing's frame.
#[inline(never)]
pub(crate) fn in_ball_unbounded(c_tilde: &[u8; field::C_TILDE_BYTES], output: &mut Poly) {
    let mut sponge = SecretShake256::from_c_tilde(c_tilde);
    let _ = in_ball_from_source(&mut sponge, usize::MAX, output);
}

/// Samples the sparse challenge polynomial `c` under Subtensor's consensus bound
/// (`<= 221` logical SHAKE256 bytes including the 8 sign bytes) using a public SHAKE256 sponge,
/// returning `false` on exhaustion.
// reason: stack-frame barrier keeping the 200-byte SHAKE256 sponge out of verify's frame.
#[inline(never)]
pub(crate) fn in_ball_bounded(c_tilde: &[u8; field::C_TILDE_BYTES], output: &mut Poly) -> bool {
    let mut sponge = PublicShake256::from_c_tilde(c_tilde);
    in_ball_from_source(&mut sponge, SAMPLE_IN_BALL_MAX_INDEX_BYTES, output)
}

/// Unified `SampleInBall` reading 8 sign bytes from lane 0 of the first block and at most
/// `max_index_bytes` subsequent index bytes from `source`, using `field::TAU` (`49`).
pub(crate) fn in_ball_from_source<S: BlockSource>(
    source: &mut S,
    max_index_bytes: usize,
    output: &mut Poly,
) -> bool {
    in_ball_tau_from_source(source, field::TAU, max_index_bytes, output)
}

/// Unified `SampleInBall` for any FIPS 204 challenge weight `tau`.
pub(crate) fn in_ball_tau_from_source<S: BlockSource>(
    source: &mut S,
    tau: usize,
    max_index_bytes: usize,
    output: &mut Poly,
) -> bool {
    output.clear();
    source.advance();
    let mut signs = Zeroizing::new(source.block().first().copied().unwrap_or(0_u64));
    let mut lane_index: usize = 1;
    let mut byte_in_lane: u32 = 0;
    let mut remaining_bytes = max_index_bytes;
    let start = field::N.saturating_sub(tau);
    for target in start..field::N {
        let Some(pick) = next_ball_pick(
            source,
            &mut lane_index,
            &mut byte_in_lane,
            &mut remaining_bytes,
            target,
        ) else {
            return false;
        };
        let moved = output.coefficients().get(pick).copied().unwrap_or(0_i32);
        if let Some(target_slot) = output.coefficients_mut().get_mut(target) {
            *target_slot = moved;
        }
        let [low_byte, ..] = signs.to_le_bytes();
        let bit = i32::from(low_byte & 1);
        *signs >>= 1_u32;
        // reason: `bit` is `0` or `1`, so `1 - 2 * bit` is `+1` or `-1`.
        let sign = 1_i32.wrapping_sub(bit.wrapping_mul(2));
        if let Some(pick_slot) = output.coefficients_mut().get_mut(pick) {
            *pick_slot = sign;
        }
    }
    true
}

/// Draws bytes from `source` within `remaining_bytes` until `usize::from(byte) <= target`.
fn next_ball_pick<S: BlockSource>(
    source: &mut S,
    lane_index: &mut usize,
    byte_in_lane: &mut u32,
    remaining_bytes: &mut usize,
    target: usize,
) -> Option<usize> {
    // Bound: bounded verification caps `remaining_bytes` at 213; unbounded signing follows FIPS
    // 204 where `target >= 207` accepts each byte with probability >= 208/256.
    loop {
        if *remaining_bytes == 0 {
            return None;
        }
        if *byte_in_lane == LANE_BYTES_U32 {
            *byte_in_lane = 0;
            *lane_index = lane_index.wrapping_add(1);
        }
        if *lane_index >= source.block().len() {
            source.advance();
            *lane_index = 0;
            *byte_in_lane = 0;
        }
        let lane = source.block().get(*lane_index).copied()?;
        let shift = (*byte_in_lane).wrapping_mul(u8::BITS);
        let [byte, ..] = lane.wrapping_shr(shift).to_le_bytes();
        *byte_in_lane = byte_in_lane.wrapping_add(1);
        *remaining_bytes = remaining_bytes.saturating_sub(1);
        let pick = usize::from(byte);
        if pick <= target {
            return Some(pick);
        }
    }
}
