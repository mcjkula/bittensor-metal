//! xxHash64, the non-cryptographic hash behind Substrate's `Twox` hashers. Its input is public,
//! so it holds no secret and runs in any timing mode.

use crate::cast;
use crate::hash::block::Pending;

/// Bytes of a stripe, the block of xxHash64.
const STRIPE_BYTES: usize = 32;

/// Bytes of one lane.
const LANE_BYTES: usize = size_of::<u64>();

/// Bytes of the half lane the tail may hold.
const HALF_LANE_BYTES: usize = size_of::<u32>();

/// The first prime of xxHash64.
const PRIME_1: u64 = 0x9E37_79B1_85EB_CA87;

/// The second prime of xxHash64.
const PRIME_2: u64 = 0xC2B2_AE3D_27D4_EB4F;

/// The third prime of xxHash64.
const PRIME_3: u64 = 0x1656_67B1_9E37_79F9;

/// The fourth prime of xxHash64.
const PRIME_4: u64 = 0x85EB_CA77_C2B2_AE63;

/// The fifth prime of xxHash64.
const PRIME_5: u64 = 0x27D4_EB2F_1656_67C5;

/// The rotation of a lane in one round.
const ROUND_ROTATION: u32 = 31;

/// The rotations that combine the four lanes.
const LANE_ROTATIONS: [u32; LANES] = [1, 7, 12, 18];

/// The rotation after a whole lane of the tail.
const LANE_TAIL_ROTATION: u32 = 27;

/// The rotation after a half lane of the tail.
const HALF_LANE_TAIL_ROTATION: u32 = 23;

/// The rotation after a byte of the tail.
const BYTE_TAIL_ROTATION: u32 = 11;

/// The first shift of the final avalanche.
const AVALANCHE_FIRST_SHIFT: u32 = 33;

/// The second shift of the final avalanche.
const AVALANCHE_SECOND_SHIFT: u32 = 29;

/// The third shift of the final avalanche.
const AVALANCHE_THIRD_SHIFT: u32 = 32;

/// Accumulator lanes of a stripe.
const LANES: usize = 4;

// laws: unverified -- derived Debug formats inner unverified Pending state
/// The xxHash64 state of a message being hashed under one seed. Finishing does not consume it.
#[derive(Debug)]
pub struct XxHash64 {
    /// The seed.
    seed: u64,
    /// Bytes of the message so far, modulo 2^64.
    total_len: u64,
    /// The four accumulator lanes.
    lanes: [u64; LANES],
    /// Input that does not yet fill a stripe.
    pending: Pending<STRIPE_BYTES>,
}

impl XxHash64 {
    /// The state of no input yet under `seed`; Substrate names the seed of each lane it uses.
    #[must_use]
    pub const fn with_seed(seed: u64) -> Self {
        Self { seed, total_len: 0, lanes: initial_lanes(seed), pending: Pending::EMPTY }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// The hash of the input so far, as a number; the caller chooses its byte order.
    #[must_use]
    pub fn finish(&self) -> u64 {
        let hash = if self.total_len >= cast::widen_usize_to_u64(STRIPE_BYTES) {
            converged_lanes(&self.lanes)
        } else {
            self.seed.wrapping_add(PRIME_5)
        };
        finalize_tail(hash.wrapping_add(self.total_len), self.pending.input())
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs `input`; nothing of it is kept borrowed.
    pub fn update(&mut self, input: &[u8]) {
        self.total_len = self.total_len.wrapping_add(cast::widen_usize_to_u64(input.len()));
        let lanes = &mut self.lanes;
        self.pending.absorb(input, |stripe| consume(stripe, lanes));
    }
}

/// The xxHash64 of `input` under `seed`. Constant inputs, such as the storage prefixes of
/// named entries, hash at compile time.
// reason: one copy for every twox width: inlined, each export carried its own and the Cortex-M33
// KAT link took 1,128 more bytes of code, with the stack of each within 20 bytes.
// laws: unverified -- iterates or splits byte slices via core::slice
#[inline(never)]
#[must_use]
pub const fn digest(seed: u64, input: &[u8]) -> u64 {
    let (stripes, tail) = input.as_chunks::<STRIPE_BYTES>();
    let hash =
        if stripes.is_empty() { seed.wrapping_add(PRIME_5) } else { hash_stripes(seed, stripes) };
    finalize_tail(hash.wrapping_add(cast::widen_usize_to_u64(input.len())), tail)
}

/// Processes one or more whole stripes and converges the four lanes into one word.
// reason: kept out of line from [`digest`] so short inputs (< 32 bytes) skip lane setup and its
// spill frame, and the 4-lane stripe loop is not unrolled across both paths.
#[inline(never)]
const fn hash_stripes(seed: u64, mut stripes: &[[u8; STRIPE_BYTES]]) -> u64 {
    let mut lanes = initial_lanes(seed);
    // Bound: each pass consumes one 32-byte stripe from `stripes` until empty.
    while let Some((stripe, rest)) = stripes.split_first() {
        consume(stripe, &mut lanes);
        stripes = rest;
    }
    converged_lanes(&lanes)
}

/// The four lanes before any stripe under `seed`.
const fn initial_lanes(seed: u64) -> [u64; LANES] {
    [
        seed.wrapping_add(PRIME_1).wrapping_add(PRIME_2),
        seed.wrapping_add(PRIME_2),
        seed,
        seed.wrapping_sub(PRIME_1),
    ]
}

/// Mixes one stripe into the four lanes.
const fn consume(stripe: &[u8; STRIPE_BYTES], lanes: &mut [u64; LANES]) {
    let mut words = stripe.as_slice();
    let mut rest = lanes.as_mut_slice();
    // Bound: each pass consumes one lane and one 8-byte word across the four lanes.
    while let (Some((lane, later)), Some((word, after))) =
        (rest.split_first_mut(), words.split_first_chunk::<LANE_BYTES>())
    {
        *lane = round(*lane, u64::from_le_bytes(*word));
        rest = later;
        words = after;
    }
}

/// Mixes the remaining `tail` of fewer than a stripe's bytes into `hash` and avalanches it.
const fn finalize_tail(mut hash: u64, mut rest: &[u8]) -> u64 {
    // Bound: each pass consumes one 8-byte lane from `rest` (at most three passes).
    while let Some((lane, after)) = rest.split_first_chunk::<LANE_BYTES>() {
        hash ^= round(0, u64::from_le_bytes(*lane));
        hash = hash.rotate_left(LANE_TAIL_ROTATION).wrapping_mul(PRIME_1).wrapping_add(PRIME_4);
        rest = after;
    }
    if let Some((half, after)) = rest.split_first_chunk::<HALF_LANE_BYTES>() {
        let [b0, b1, b2, b3] = *half;
        hash ^= u64::from_le_bytes([b0, b1, b2, b3, 0, 0, 0, 0]).wrapping_mul(PRIME_1);
        hash =
            hash.rotate_left(HALF_LANE_TAIL_ROTATION).wrapping_mul(PRIME_2).wrapping_add(PRIME_3);
        rest = after;
    }
    // Bound: each pass consumes one byte from `rest` (at most three passes).
    while let Some((byte, after)) = rest.split_first() {
        hash ^= u64::from_le_bytes([*byte, 0, 0, 0, 0, 0, 0, 0]).wrapping_mul(PRIME_5);
        hash = hash.rotate_left(BYTE_TAIL_ROTATION).wrapping_mul(PRIME_1);
        rest = after;
    }
    hash ^= hash >> AVALANCHE_FIRST_SHIFT;
    hash = hash.wrapping_mul(PRIME_2);
    hash ^= hash >> AVALANCHE_SECOND_SHIFT;
    hash = hash.wrapping_mul(PRIME_3);
    hash ^= hash >> AVALANCHE_THIRD_SHIFT;
    hash
}

/// Merges the four lanes after at least one whole stripe into one word.
const fn converged_lanes(lanes: &[u64; LANES]) -> u64 {
    let [l0, l1, l2, l3] = *lanes;
    let [r0, r1, r2, r3] = LANE_ROTATIONS;
    let mut hash = l0
        .rotate_left(r0)
        .wrapping_add(l1.rotate_left(r1))
        .wrapping_add(l2.rotate_left(r2))
        .wrapping_add(l3.rotate_left(r3));
    let mut rest = lanes.as_slice();
    // Bound: each pass consumes one lane from `rest` across the four lanes.
    while let Some((lane, later)) = rest.split_first() {
        hash = merge(hash, *lane);
        rest = later;
    }
    hash
}

/// One round of a lane over one input word.
#[cfg(target_pointer_width = "64")]
const fn round(accumulator: u64, word: u64) -> u64 {
    round_body(accumulator, word)
}

/// One round of a lane over one input word.
#[cfg(not(target_pointer_width = "64"))]
// reason: keeps the 64-bit multiply-rotate-multiply in registers and stops LLVM from unrolling
// eight copies across `consume`, `merge`, and `finalize_tail` on 32-bit targets.
#[inline(never)]
const fn round(accumulator: u64, word: u64) -> u64 {
    round_body(accumulator, word)
}

/// Shared body of [`round`].
const fn round_body(accumulator: u64, word: u64) -> u64 {
    accumulator
        .wrapping_add(word.wrapping_mul(PRIME_2))
        .rotate_left(ROUND_ROTATION)
        .wrapping_mul(PRIME_1)
}

/// Folds a lane into the combined hash.
#[cfg(target_pointer_width = "64")]
const fn merge(accumulator: u64, lane: u64) -> u64 {
    merge_body(accumulator, lane)
}

/// Folds a lane into the combined hash.
#[cfg(not(target_pointer_width = "64"))]
// reason: one out-of-line copy shared across the 4 lanes in `converged_lanes` on 32-bit targets.
#[inline(never)]
const fn merge(accumulator: u64, lane: u64) -> u64 {
    merge_body(accumulator, lane)
}

/// Shared body of [`merge`].
const fn merge_body(accumulator: u64, lane: u64) -> u64 {
    (accumulator ^ round(0, lane)).wrapping_mul(PRIME_1).wrapping_add(PRIME_4)
}
