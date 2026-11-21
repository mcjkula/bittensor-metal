//! The 80 SHA-512 rounds for hosted targets: eight rounds to a pass, each with its roles fixed,
//! so that no working variable moves.

use crate::hash::sha2;

/// Runs every round over the working variables `work`, extending the schedule in `words`.
pub(crate) fn rounds(
    words: &mut [u64; sha2::SCHEDULE_WORDS],
    work: &mut [u64; sha2::CHAINING_WORDS],
) {
    let mut addends = [0_u64; sha2::SHA512_ROUNDS_PER_GROUP];
    // reason: the constants come in groups of eight rounds, the step of the round numbers.
    for (first, constants) in
        (0_usize..).step_by(sha2::SHA512_ROUNDS_PER_GROUP).zip(&sha2::SHA512_ROUND_CONSTANTS)
    {
        // reason: one addend per constant of the group, and the round numbers do not end.
        for ((addend, constant), round) in addends.iter_mut().zip(constants).zip(first..) {
            *addend = constant.wrapping_add(sha2::sha512_word(round, words));
        }
        group(&addends, work);
    }
}

/// Runs eight rounds, the role of each working variable moving back by one per round.
const fn group(
    addends: &[u64; sha2::SHA512_ROUNDS_PER_GROUP],
    work: &mut [u64; sha2::CHAINING_WORDS],
) {
    let [a0, a1, a2, a3, a4, a5, a6, a7] = *addends;
    let [v0, v1, v2, v3, v4, v5, v6, v7] = work;
    sha2::sha512_round(
        [&mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7],
        a0,
    );
    sha2::sha512_round(
        [&mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6],
        a1,
    );
    sha2::sha512_round(
        [&mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5],
        a2,
    );
    sha2::sha512_round(
        [&mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4],
        a3,
    );
    sha2::sha512_round(
        [&mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3],
        a4,
    );
    sha2::sha512_round(
        [&mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2],
        a5,
    );
    sha2::sha512_round(
        [&mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1],
        a6,
    );
    sha2::sha512_round([v1, v2, v3, v4, v5, v6, v7, v0], a7);
}
