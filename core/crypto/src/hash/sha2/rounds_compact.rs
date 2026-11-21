//! The 80 SHA-512 rounds for freestanding targets: one round to a pass, which keeps the code
//! small. The roles `a` to `h` move over the working variables by index so that no
//! variable moves between rounds. SHA-256 moves its roles with the same helpers.

use crate::hash::sha2;

/// The mask that wraps a role index into the eight working variables.
const ROLE_MASK: usize = sha2::CHAINING_WORDS - 1;

/// The role index of `a`.
const ROLE_A: usize = 0;

/// The role index of `b`.
const ROLE_B: usize = 1;

/// The role index of `c`.
const ROLE_C: usize = 2;

/// The role index of `d`, the variable the round adds `h` into.
pub(crate) const ROLE_D: usize = 3;

/// The role index of `e`.
const ROLE_E: usize = 4;

/// The role index of `f`.
const ROLE_F: usize = 5;

/// The role index of `g`.
const ROLE_G: usize = 6;

/// The role index of `h`, the variable the round replaces.
pub(crate) const ROLE_H: usize = 7;

/// Runs every round over the working variables `work`, extending the schedule in `words`.
// reason: one loop over the block words and one over the extended schedule, with each round
// reading its word from the ring after big sigma 1 and choice, takes `sha512_compress` on
// Cortex-M33 from 14,441 to 13,859 instructions per block.
pub(crate) fn rounds(
    words: &mut [u64; sha2::SCHEDULE_WORDS],
    work: &mut [u64; sha2::CHAINING_WORDS],
) {
    let constants = sha2::SHA512_ROUND_CONSTANTS.as_flattened();
    let mut remaining = constants.iter();
    // reason: the range stops at the block words, before the 80 constants run out.
    for (round, constant) in (0..sha2::SCHEDULE_WORDS).zip(remaining.by_ref()) {
        round_at(round, *constant, words, work);
    }
    // reason: the constants left are those of the rounds from `SCHEDULE_WORDS` to the last.
    for (round, constant) in (sha2::SCHEDULE_WORDS..constants.len()).zip(remaining) {
        sha2::sha512_extend(round, words);
        round_at(round, *constant, words, work);
    }
}

/// Runs `round` over the working variables `work`, with its round `constant` and its message
/// word in the ring `words`. The variable of each role is updated in place.
fn round_at(
    round: usize,
    constant: u64,
    words: &[u64; sha2::SCHEDULE_WORDS],
    work: &mut [u64; sha2::CHAINING_WORDS],
) {
    let [e1, e2, e3] = sha2::SHA512_BIG_SIGMA1;
    let ve = role_value(work, ROLE_E, round);
    add_to_role(
        ROLE_H,
        round,
        ve.rotate_right(e1) ^ ve.rotate_right(e2) ^ ve.rotate_right(e3),
        work,
    );
    let (vf, vg) = (role_value(work, ROLE_F, round), role_value(work, ROLE_G, round));
    add_to_role(ROLE_H, round, vg ^ (ve & (vf ^ vg)), work);
    add_to_role(ROLE_H, round, constant.wrapping_add(sha2::ring_word(words, round)), work);
    add_to_role(ROLE_D, round, role_value(work, ROLE_H, round), work);
    let [a1, a2, a3] = sha2::SHA512_BIG_SIGMA0;
    let va = role_value(work, ROLE_A, round);
    add_to_role(
        ROLE_H,
        round,
        va.rotate_right(a1) ^ va.rotate_right(a2) ^ va.rotate_right(a3),
        work,
    );
    let (vb, vc) = (role_value(work, ROLE_B, round), role_value(work, ROLE_C, round));
    add_to_role(ROLE_H, round, (va & (vb | vc)) | (vb & vc), work);
}

/// Adds `value` to the working variable that plays role `offset` in `round`.
fn add_to_role(offset: usize, round: usize, value: u64, work: &mut [u64; sha2::CHAINING_WORDS]) {
    if let Some(slot) = work.get_mut(offset.wrapping_sub(round) & ROLE_MASK) {
        *slot = slot.wrapping_add(value);
    }
}

/// The working variable that plays role `offset` in `round`.
pub(crate) fn role_value<T: Copy>(
    work: &[T; sha2::CHAINING_WORDS],
    offset: usize,
    round: usize,
) -> T {
    let [first, ..] = work;
    *work.get(offset.wrapping_sub(round) & ROLE_MASK).unwrap_or(first)
}

/// Stores `value` in the working variable that plays role `offset` in `round`.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn store_role<T>(
    offset: usize,
    round: usize,
    value: T,
    work: &mut [T; sha2::CHAINING_WORDS],
) {
    if let Some(slot) = work.get_mut(offset.wrapping_sub(round) & ROLE_MASK) {
        *slot = value;
    }
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;

    /// Seed of the drawn working variables and schedules.
    const SEED: u64 = 0x5348_4135_3132;

    #[test]
    fn the_compact_rounds_agree_with_the_unrolled_rounds() {
        let mut draws = SplitMix64::new(SEED);
        for _ in 0_u32..64 {
            let mut work = [0_u64; sha2::CHAINING_WORDS];
            let mut words = [0_u64; sha2::SCHEDULE_WORDS];
            for value in work.iter_mut().chain(words.iter_mut()) {
                *value = draws.draw();
            }
            let mut compact_work = work;
            let mut compact_words = words;
            rounds(&mut compact_words, &mut compact_work);
            sha2::rounds::rounds(&mut words, &mut work);
            assert_eq!(compact_work, work);
            assert_eq!(compact_words, words);
        }
    }
}
