//! Split 32-bit word SHA-512 rounds and schedule extension for 32-bit targets.
//!
//! Each 64-bit word is split into `(hi, lo)` `u32` halves so every 64-bit rotation compiles to
//! shifted-operand 32-bit `EOR` instructions (`big_sigma0`/`big_sigma1` in 12 instructions,
//! `small_sigma0`/`small_sigma1` in 11 instructions) and `t1` stays in registers instead of
//! reloading `work[h]` six times per round, folding directly into the chaining value.

use zeroize::Zeroize as _;

use crate::cast;
use crate::hash::sha2::{self, Scrub};

/// Splits a 64-bit word into `(high, low)` 32-bit halves.
const fn split(word: u64) -> (u32, u32) {
    (cast::truncate_u64_to_u32(word >> u32::BITS), cast::truncate_u64_to_u32(word))
}

/// Joins `(high, low)` 32-bit halves into one 64-bit word.
fn join(pair: (u32, u32)) -> u64 {
    (u64::from(pair.0) << u32::BITS) | u64::from(pair.1)
}

/// Adds two split 64-bit words modulo `2^64` (`ADDS` + `ADCS` on Cortex-M33).
#[inline]
fn add64(left: (u32, u32), right: (u32, u32)) -> (u32, u32) {
    let (lo, carry) = left.1.carrying_add(right.1, false);
    let (hi, _) = left.0.carrying_add(right.0, carry);
    (hi, lo)
}

/// One 32-bit half of `Sigma0(x) = rotr(28) ^ rotr(34) ^ rotr(39)`.
const fn big_sigma0_half(primary: u32, other: u32) -> u32 {
    (primary >> 28_u32)
        ^ (primary << 30_u32)
        ^ (primary << 25_u32)
        ^ (other << 4_u32)
        ^ (other >> 2_u32)
        ^ (other >> 7_u32)
}

/// `Sigma0(x) = rotr(28) ^ rotr(34) ^ rotr(39)` on split 32-bit halves.
const fn big_sigma0(word: (u32, u32)) -> (u32, u32) {
    (big_sigma0_half(word.0, word.1), big_sigma0_half(word.1, word.0))
}

/// One 32-bit half of `Sigma1(x) = rotr(14) ^ rotr(18) ^ rotr(41)`.
const fn big_sigma1_half(primary: u32, other: u32) -> u32 {
    (primary >> 14_u32)
        ^ (primary >> 18_u32)
        ^ (primary << 23_u32)
        ^ (other << 18_u32)
        ^ (other << 14_u32)
        ^ (other >> 9_u32)
}

/// `Sigma1(x) = rotr(14) ^ rotr(18) ^ rotr(41)` on split 32-bit halves.
const fn big_sigma1(word: (u32, u32)) -> (u32, u32) {
    (big_sigma1_half(word.0, word.1), big_sigma1_half(word.1, word.0))
}

/// `sigma0(x) = rotr(1) ^ rotr(8) ^ shr(7)` on split 32-bit halves.
const fn small_sigma0(word: (u32, u32)) -> (u32, u32) {
    let (hi, lo) = word;
    let out_hi = (hi >> 1_u32) ^ (hi >> 8_u32) ^ (hi >> 7_u32) ^ (lo << 31_u32) ^ (lo << 24_u32);
    let out_lo = (lo >> 1_u32)
        ^ (lo >> 8_u32)
        ^ (lo >> 7_u32)
        ^ (hi << 31_u32)
        ^ (hi << 24_u32)
        ^ (hi << 25_u32);
    (out_hi, out_lo)
}

/// `sigma1(x) = rotr(19) ^ rotr(61) ^ shr(6)` on split 32-bit halves.
const fn small_sigma1(word: (u32, u32)) -> (u32, u32) {
    let (hi, lo) = word;
    let out_hi = (hi >> 19_u32) ^ (hi << 3_u32) ^ (hi >> 6_u32) ^ (lo << 13_u32) ^ (lo >> 29_u32);
    let out_lo = (lo >> 19_u32)
        ^ (lo << 3_u32)
        ^ (lo >> 6_u32)
        ^ (hi << 13_u32)
        ^ (hi >> 29_u32)
        ^ (hi << 26_u32);
    (out_hi, out_lo)
}

/// Extends the SHA-512 schedule ring at `round`, stores the new word, and returns it split.
#[inline]
fn extend_word(round: usize, words: &mut [u64; sha2::SCHEDULE_WORDS]) -> (u32, u32) {
    let mut sum = split(sha2::ring_word(words, round));
    sum = add64(
        sum,
        small_sigma0(split(sha2::ring_word(words, round.wrapping_add(sha2::SIGMA0_DISTANCE)))),
    );
    sum = add64(sum, split(sha2::ring_word(words, round.wrapping_add(sha2::ADDEND_DISTANCE))));
    sum = add64(
        sum,
        small_sigma1(split(sha2::ring_word(words, round.wrapping_add(sha2::SIGMA1_DISTANCE)))),
    );
    if let Some(slot) = words.get_mut(round & sha2::RING_MASK) {
        *slot = join(sum);
    }
    sum
}

/// Returns the split message word for `round`, extending the schedule ring past the first block.
#[inline]
fn step_word(round: usize, schedule: &mut [u64; sha2::SCHEDULE_WORDS]) -> (u32, u32) {
    if round < sha2::SCHEDULE_WORDS {
        split(sha2::ring_word(schedule, round))
    } else {
        extend_word(round, schedule)
    }
}

/// Runs one split-word SHA-512 round with statically assigned role references.
#[inline]
fn round_step(roles: [&mut (u32, u32); sha2::CHAINING_WORDS], addend: (u32, u32)) {
    let [va, vb, vc, vd, ve, vf, vg, vh] = roles;
    let choice = (vg.0 ^ (ve.0 & (vf.0 ^ vg.0)), vg.1 ^ (ve.1 & (vf.1 ^ vg.1)));
    let mut t1 = add64(*vh, addend);
    t1 = add64(t1, big_sigma1(*ve));
    t1 = add64(t1, choice);
    *vd = add64(*vd, t1);

    let majority = ((va.0 & (vb.0 | vc.0)) | (vb.0 & vc.0), (va.1 & (vb.1 | vc.1)) | (vb.1 & vc.1));
    *vh = add64(add64(t1, big_sigma0(*va)), majority);
}

/// Runs all 80 SHA-512 rounds over `state` in 8-round statically rotated groups and folds the
/// result directly back into `state`, wiping `split_work` when `scrub` is [`Scrub::Wipe`].
pub(crate) fn rounds(
    words: &mut [u64; sha2::SCHEDULE_WORDS],
    state: &mut [u64; sha2::CHAINING_WORDS],
    scrub: Scrub,
) {
    let mut split_work = state.map(split);
    let [v0, v1, v2, v3, v4, v5, v6, v7] = &mut split_work;
    // reason: the 80 round constants are stored as 10 groups of 8 rounds.
    for (first, constants) in
        (0_usize..).step_by(sha2::SHA512_ROUNDS_PER_GROUP).zip(&sha2::SHA512_ROUND_CONSTANTS)
    {
        let [k0, k1, k2, k3, k4, k5, k6, k7] = *constants;
        let a0 = add64(split(k0), step_word(first, words));
        round_step(
            [&mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7],
            a0,
        );
        let a1 = add64(split(k1), step_word(first.wrapping_add(1), words));
        round_step(
            [&mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6],
            a1,
        );
        let a2 = add64(split(k2), step_word(first.wrapping_add(2), words));
        round_step(
            [&mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5],
            a2,
        );
        let a3 = add64(split(k3), step_word(first.wrapping_add(3), words));
        round_step(
            [&mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4],
            a3,
        );
        let a4 = add64(split(k4), step_word(first.wrapping_add(4), words));
        round_step(
            [&mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3],
            a4,
        );
        let a5 = add64(split(k5), step_word(first.wrapping_add(5), words));
        round_step(
            [&mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2],
            a5,
        );
        let a6 = add64(split(k6), step_word(first.wrapping_add(6), words));
        round_step(
            [&mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1],
            a6,
        );
        let a7 = add64(split(k7), step_word(first.wrapping_add(7), words));
        round_step(
            [&mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0],
            a7,
        );
    }
    // reason: both arrays hold the eight chaining words.
    for (state_word, pair) in state.iter_mut().zip(split_work) {
        // reason: as in SHA-256, the barrier keeps each chaining word one stored value.
        *state_word = bittensor_timing::opaque_u64(state_word.wrapping_add(join(pair)));
    }
    if scrub == Scrub::Wipe {
        for (hi, lo) in &mut split_work {
            hi.zeroize();
            lo.zeroize();
        }
    }
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;
    use crate::hash::sha2::rounds_compact;

    #[test]
    fn split_sigmas_match_u64_definitions() {
        let mut draws = SplitMix64::new(0x5348_4135_3132_3332);
        for _ in 0_u32..1_000 {
            let value = draws.draw();
            let split_value = split(value);
            assert_eq!(join(split_value), value);
            assert_eq!(
                join(big_sigma0(split_value)),
                value.rotate_right(28) ^ value.rotate_right(34) ^ value.rotate_right(39)
            );
            assert_eq!(
                join(big_sigma1(split_value)),
                value.rotate_right(14) ^ value.rotate_right(18) ^ value.rotate_right(41)
            );
            assert_eq!(
                join(small_sigma0(split_value)),
                value.rotate_right(1) ^ value.rotate_right(8) ^ (value >> 7_u32)
            );
            assert_eq!(
                join(small_sigma1(split_value)),
                value.rotate_right(19) ^ value.rotate_right(61) ^ (value >> 6_u32)
            );
        }
    }

    #[test]
    fn rounds32_agrees_with_64bit_twins_on_256_random_blocks() {
        let mut draws = SplitMix64::new(0x5348_4135_3132_4633);
        for _ in 0_u32..256 {
            let mut initial = [0_u64; sha2::CHAINING_WORDS];
            let mut words = [0_u64; sha2::SCHEDULE_WORDS];
            for value in initial.iter_mut().chain(words.iter_mut()) {
                *value = draws.draw();
            }
            let mut state32_wipe = initial;
            let mut words32_wipe = words;
            let mut state32_keep = initial;
            let mut words32_keep = words;
            let mut work = initial;
            let mut work_compact = initial;
            let mut words_compact = words;
            rounds(&mut words32_wipe, &mut state32_wipe, Scrub::Wipe);
            rounds(&mut words32_keep, &mut state32_keep, Scrub::Keep);
            sha2::rounds::rounds(&mut words, &mut work);
            rounds_compact::rounds(&mut words_compact, &mut work_compact);
            let mut expected = initial;
            // reason: both arrays hold the eight chaining words.
            for (slot, delta) in expected.iter_mut().zip(work) {
                *slot = slot.wrapping_add(delta);
            }
            assert_eq!(state32_wipe, expected);
            assert_eq!(state32_keep, expected);
            assert_eq!(words32_wipe, words);
            assert_eq!(words32_keep, words);
            assert_eq!(work_compact, work);
            assert_eq!(words_compact, words);
        }
    }
}
