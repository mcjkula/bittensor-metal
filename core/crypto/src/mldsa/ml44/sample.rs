//! ML-DSA-44 pseudorandom sampling (`RejBoundedPoly` for `eta = 2`, `ExpandMask` for
//! `gamma1 = 2^17`, and `SampleInBall` for `tau = 39`, bounded at Subtensor consensus limits
//! for verification).

use core::slice;

use zeroize::Zeroizing;

use crate::hash::keccak;
use crate::mldsa::field;
use crate::mldsa::ml44::codec;
use crate::mldsa::poly::Poly;
use crate::mldsa::sample::{self, BlockSource, PolyWrite, SecretLanes};

/// Exclusive upper bound on accepted nibbles for `eta = 2` (`0..15` maps mod 5 to `0..=4`).
const MAX_ETA2_NIBBLE_EXCLUSIVE: u8 = 15;

/// Bit mask for an 18-bit `u64` coefficient.
const MASK_18_U64: u64 = 0x0003_FFFF;

/// Bits per pair of 18-bit `ExpandMask` coefficients (`2 * 18 = 36`).
const MASK_PAIR_BITS: u32 = 36;

/// Coefficient quads per 18-bit `ExpandMask` polynomial (`256 / 4 = 64`).
const MASK_QUADS: usize = field::N / 4;

/// Consumes 16 nibbles from one Keccak lane for `eta = 2`, filling 8-symbol groups into `coeffs`
/// and 3-byte `packed` chunks, returning `true` once all 32 groups are filled.
fn absorb_eta2_lane(
    raw_lane: u64,
    keep_mask: i32,
    buffer: &mut [u8; codec::ETA_GROUP_BYTES],
    buffered: &mut usize,
    coeffs: &mut slice::IterMut<'_, [i32; codec::ETA_GROUP_BYTES]>,
    packed: &mut slice::IterMut<'_, [u8; codec::ETA_PACK_BYTES]>,
) -> bool {
    let mut lane = raw_lane;
    for _ in 0..sample::LANE_NIBBLES {
        let [least_byte, ..] = lane.to_le_bytes();
        let nibble = least_byte & sample::LOW_NIBBLE_MASK;
        lane >>= 4_u32;
        if nibble >= MAX_ETA2_NIBBLE_EXCLUSIVE {
            continue;
        }
        // reason: for `nibble in 0..15`, `(nibble * 205) >> 10 == nibble / 5`, giving `nibble % 5`.
        let quotient = (u32::from(nibble).wrapping_mul(205)) >> 10_u32;
        let mod5 = nibble.wrapping_sub(codec::low_byte(quotient.wrapping_mul(5)));
        if let Some(slot) = buffer.get_mut(*buffered) {
            *slot = mod5;
        }
        *buffered = buffered.wrapping_add(1);
        if *buffered != codec::ETA_GROUP_BYTES {
            continue;
        }
        *buffered = 0;
        if let (Some(group), Some(pack_slot)) = (coeffs.next(), packed.next()) {
            // reason: both `group` and `buffer` have length `codec::ETA_GROUP_BYTES` (8).
            for (coeff_slot, &symbol) in group.iter_mut().zip(buffer.iter()) {
                *coeff_slot = (*coeff_slot & keep_mask)
                    .wrapping_add(codec::ETA.wrapping_sub(i32::from(symbol)));
            }
            *pack_slot = codec::pack_eta2_oct(*buffer);
        }
        if coeffs.len() == 0 {
            return true;
        }
    }
    false
}

/// Samples one secret polynomial `s1[r]` or `s2[r]` with FIPS 204 Algorithm 31 (`RejBoundedPoly`,
/// `eta = 2`), packing 3-bit symbols into `output_packed` while writing or adding into
/// `output_poly`.
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of keygen's frame.
#[inline(never)]
pub(crate) fn rej_bounded_poly_pack(
    rho_prime: &[u8; sample::SEED_64_BYTES],
    nonce: u16,
    write_mode: PolyWrite,
    output_poly: &mut Poly,
    output_packed: &mut [u8; codec::ETA_POLY_BYTES],
) {
    let keep_mask: i32 = match write_mode {
        PolyWrite::Assign => 0_i32,
        PolyWrite::AddAssign => -1_i32,
    };
    let mut state = Zeroizing::new(SecretLanes::ZERO);
    sample::load_seed64_nonce_lanes(rho_prime, nonce, state.lanes_mut());
    let (coeff_groups, _) =
        output_poly.coefficients_mut().as_chunks_mut::<{ codec::ETA_GROUP_BYTES }>();
    let (pack_groups, _) = output_packed.as_chunks_mut::<{ codec::ETA_PACK_BYTES }>();
    let mut coeffs = coeff_groups.iter_mut();
    let mut packed = pack_groups.iter_mut();
    let mut buffer = Zeroizing::new([0_u8; codec::ETA_GROUP_BYTES]);
    let mut buffered: usize = 0;
    // Bound: none in FIPS 204; each nibble is accepted with probability 15/16.
    while coeffs.len() != 0 {
        keccak::permute_secret(state.lanes_mut());
        for &raw_lane in &state.lanes()[..sample::SHAKE256_RATE_LANES] {
            if absorb_eta2_lane(
                raw_lane,
                keep_mask,
                &mut buffer,
                &mut buffered,
                &mut coeffs,
                &mut packed,
            ) {
                return;
            }
        }
    }
}

/// Pulls 36 bits (two 18-bit `ExpandMask` symbols) from a streaming Keccak lane cursor.
fn next_pair_36(
    lanes: &mut [u64; keccak::LANES],
    lane_index: &mut usize,
    bits: &mut u64,
    available: &mut u32,
) -> (i32, i32) {
    let pair_bits = if *available >= MASK_PAIR_BITS {
        let raw = *bits;
        *bits >>= MASK_PAIR_BITS;
        *available = available.wrapping_sub(MASK_PAIR_BITS);
        raw
    } else {
        if *lane_index == sample::SHAKE256_RATE_LANES {
            keccak::permute_secret(lanes);
            *lane_index = 0;
        }
        let lane = lanes.get(*lane_index).copied().unwrap_or(0);
        *lane_index = lane_index.wrapping_add(1);
        let raw = *bits | lane.wrapping_shl(*available);
        let need = MASK_PAIR_BITS.wrapping_sub(*available);
        *bits = lane.wrapping_shr(need);
        *available = sample::LANE_BITS.wrapping_sub(need);
        raw
    };
    let v0 = crate::cast::truncate_u64_to_u32(pair_bits & MASK_18_U64).cast_signed();
    let v1 = crate::cast::truncate_u64_to_u32((pair_bits >> 18_u32) & MASK_18_U64).cast_signed();
    (codec::GAMMA1.wrapping_sub(v0), codec::GAMMA1.wrapping_sub(v1))
}

/// Streams the 64 coefficient quads of FIPS 204 Algorithm 34 (`ExpandMask`, `gamma1 = 2^17`).
fn expand_mask_stream<F: FnMut([i32; codec::Z_QUAD_LEN])>(
    rho_prime_prime: &[u8; sample::SEED_64_BYTES],
    nonce: u16,
    mut consume: F,
) {
    let mut state = Zeroizing::new(SecretLanes::ZERO);
    sample::load_seed64_nonce_lanes(rho_prime_prime, nonce, state.lanes_mut());
    let mut lane_index = sample::SHAKE256_RATE_LANES;
    let mut bits: u64 = 0;
    let mut available: u32 = 0;
    for _ in 0..MASK_QUADS {
        let (y0, y1) = next_pair_36(state.lanes_mut(), &mut lane_index, &mut bits, &mut available);
        let (y2, y3) = next_pair_36(state.lanes_mut(), &mut lane_index, &mut bits, &mut available);
        consume([y0, y1, y2, y3]);
    }
}

/// Samples one masking polynomial `y[r]` for ML-DSA-44 (`gamma1 = 2^17`).
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of signing's loop.
#[inline(never)]
pub(crate) fn expand_mask_poly(
    rho_prime_prime: &[u8; sample::SEED_64_BYTES],
    nonce: u16,
    output: &mut Poly,
) {
    let (quads, _) = output.coefficients_mut().as_chunks_mut::<4>();
    let mut quad_iter = quads.iter_mut();
    expand_mask_stream(rho_prime_prime, nonce, |quad| {
        if let Some(slot) = quad_iter.next() {
            *slot = quad;
        }
    });
}

/// Streams `y = ExpandMask(rho_prime_prime, nonce)`, computes `z = center_mod(y + cs1)`, packs
/// `z` into 576 bytes, and returns a constant-time `u32` mask nonzero iff `||z||_inf >= bound`.
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of signing's loop.
#[inline(never)]
pub(crate) fn expand_mask_add_check_pack(
    rho_prime_prime: &[u8; sample::SEED_64_BYTES],
    nonce: u16,
    cs1: &Poly,
    bound: i32,
    output_z: &mut [u8; codec::Z_POLY_BYTES],
) -> u32 {
    let (cs1_quads, _) = cs1.coefficients().as_chunks::<{ codec::Z_QUAD_LEN }>();
    let (z_chunks, _) = output_z.as_chunks_mut::<{ codec::Z_QUAD_BYTES }>();
    // reason: 64 coefficient quads match 64 nine-byte packed `z` chunks (576 bytes).
    let mut quad_iter = cs1_quads.iter().zip(z_chunks.iter_mut());
    let mut rejected_mask: u32 = 0;
    expand_mask_stream(rho_prime_prime, nonce, |[y0, y1, y2, y3]| {
        if let Some((&[c0, c1, c2, c3], z_chunk)) = quad_iter.next() {
            let z0 = field::center_mod(y0.wrapping_add(c0));
            let z1 = field::center_mod(y1.wrapping_add(c1));
            let z2 = field::center_mod(y2.wrapping_add(c2));
            let z3 = field::center_mod(y3.wrapping_add(c3));
            rejected_mask |= field::centered_exceeds_norm_mask(z0, bound);
            rejected_mask |= field::centered_exceeds_norm_mask(z1, bound);
            rejected_mask |= field::centered_exceeds_norm_mask(z2, bound);
            rejected_mask |= field::centered_exceeds_norm_mask(z3, bound);
            *z_chunk = codec::z_quad([z0, z1, z2, z3]);
        }
    });
    rejected_mask
}

/// Loads `c_tilde` (`32` bytes = 4 lanes) and SHAKE256 padding into zeroed `lanes`.
fn load_c_tilde_32_lanes(c_tilde: &[u8; codec::C_TILDE_BYTES], lanes: &mut [u64; keccak::LANES]) {
    let (words, _) = c_tilde.as_chunks::<{ sample::LANE_BYTES }>();
    // reason: `words` has 4 eight-byte chunks (`32` bytes), bounded by `words` inside 25 `lanes`.
    for (lane, &word) in lanes.iter_mut().zip(words) {
        *lane = u64::from_le_bytes(word);
    }
    lanes[4] = u64::from(sample::SHAKE_SUFFIX);
    lanes[sample::SHAKE256_RATE_LANES - 1] |= sample::KECCAK_FINAL_LANE_BIT;
}

/// Direct public SHAKE256 sponge for 32-byte ML-DSA-44 `c_tilde`.
struct PublicShake256C32 {
    /// 25-lane Keccak state.
    lanes: [u64; keccak::LANES],
}

impl BlockSource for PublicShake256C32 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn advance(&mut self) {
        keccak::permute_public(&mut self.lanes);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn block(&self) -> &[u64] {
        &self.lanes[..sample::SHAKE256_RATE_LANES]
    }
}

/// Direct secret SHAKE256 sponge for 32-byte ML-DSA-44 `c_tilde`.
struct SecretShake256C32 {
    /// Zeroized 25-lane Keccak state.
    state: Zeroizing<SecretLanes>,
}

impl BlockSource for SecretShake256C32 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn advance(&mut self) {
        keccak::permute_secret(self.state.lanes_mut());
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn block(&self) -> &[u64] {
        &self.state.lanes()[..sample::SHAKE256_RATE_LANES]
    }
}

/// Samples the sparse challenge polynomial `c` (`tau = 39`) for ML-DSA-44 signing.
// reason: stack-frame barrier keeping the 200-byte secret SHAKE256 sponge out of signing's frame.
#[inline(never)]
pub(crate) fn in_ball_secret(c_tilde: &[u8; codec::C_TILDE_BYTES], output: &mut Poly) {
    let mut sponge = SecretShake256C32 { state: Zeroizing::new(SecretLanes::ZERO) };
    load_c_tilde_32_lanes(c_tilde, sponge.state.lanes_mut());
    let _ = sample::in_ball_tau_from_source(&mut sponge, codec::TAU, usize::MAX, output);
}

/// Samples the sparse challenge polynomial `c` (`tau = 39`) under Subtensor's consensus bound
/// (`<= 221` total SHAKE256 bytes = 8 sign bytes + 213 index bytes), returning `false` on
/// budget exhaustion.
// reason: stack-frame barrier keeping the 200-byte public SHAKE256 sponge out of verify's frame.
#[inline(never)]
pub(crate) fn in_ball_bounded(c_tilde: &[u8; codec::C_TILDE_BYTES], output: &mut Poly) -> bool {
    let mut sponge = PublicShake256C32 { lanes: [0_u64; keccak::LANES] };
    load_c_tilde_32_lanes(c_tilde, &mut sponge.lanes);
    sample::in_ball_tau_from_source(
        &mut sponge,
        codec::TAU,
        sample::SAMPLE_IN_BALL_MAX_INDEX_BYTES,
        output,
    )
}
