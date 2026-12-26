//! The 80 SHA-512 rounds for hosted targets: unrolled in 16-round schedule periods with fixed
//! roles so every schedule slot is a compile-time constant and no working variable moves.

use crate::hash::sha2;

/// Runs every round over the working variables `work`, extending the schedule in `words`.
pub(crate) fn rounds(
    words: &mut [u64; sha2::SCHEDULE_WORDS],
    work: &mut [u64; sha2::CHAINING_WORDS],
) {
    let (periods, _) = sha2::SHA512_ROUND_CONSTANTS.as_chunks::<2>();
    let Some(([first_lo, first_hi], extended_periods)) = periods.split_first() else { return };
    initial_period(first_lo, first_hi, words, work);
    for [lo_constants, hi_constants] in extended_periods {
        extended_period(lo_constants, hi_constants, words, work);
    }
}

/// Runs the initial 16 rounds directly from the block words.
const fn initial_period(
    lo_constants: &[u64; sha2::SHA512_ROUNDS_PER_GROUP],
    hi_constants: &[u64; sha2::SHA512_ROUNDS_PER_GROUP],
    words: &[u64; sha2::SCHEDULE_WORDS],
    work: &mut [u64; sha2::CHAINING_WORDS],
) {
    let [w0, w1, w2, w3, w4, w5, w6, w7, w8, w9, w10, w11, w12, w13, w14, w15] = *words;
    let [k0, k1, k2, k3, k4, k5, k6, k7] = *lo_constants;
    group(
        &[
            k0.wrapping_add(w0),
            k1.wrapping_add(w1),
            k2.wrapping_add(w2),
            k3.wrapping_add(w3),
            k4.wrapping_add(w4),
            k5.wrapping_add(w5),
            k6.wrapping_add(w6),
            k7.wrapping_add(w7),
        ],
        work,
    );
    let [k8, k9, k10, k11, k12, k13, k14, k15] = *hi_constants;
    group(
        &[
            k8.wrapping_add(w8),
            k9.wrapping_add(w9),
            k10.wrapping_add(w10),
            k11.wrapping_add(w11),
            k12.wrapping_add(w12),
            k13.wrapping_add(w13),
            k14.wrapping_add(w14),
            k15.wrapping_add(w15),
        ],
        work,
    );
}

/// Runs one extended 16-round period with compile-time constant schedule slots `0..16`.
fn extended_period(
    lo_constants: &[u64; sha2::SHA512_ROUNDS_PER_GROUP],
    hi_constants: &[u64; sha2::SHA512_ROUNDS_PER_GROUP],
    words: &mut [u64; sha2::SCHEDULE_WORDS],
    work: &mut [u64; sha2::CHAINING_WORDS],
) {
    let [k0, k1, k2, k3, k4, k5, k6, k7] = *lo_constants;
    let w0 = sha2::sha512_extend(0, words);
    let w1 = sha2::sha512_extend(1, words);
    let w2 = sha2::sha512_extend(2, words);
    let w3 = sha2::sha512_extend(3, words);
    let w4 = sha2::sha512_extend(4, words);
    let w5 = sha2::sha512_extend(5, words);
    let w6 = sha2::sha512_extend(6, words);
    let w7 = sha2::sha512_extend(7, words);
    group(
        &[
            k0.wrapping_add(w0),
            k1.wrapping_add(w1),
            k2.wrapping_add(w2),
            k3.wrapping_add(w3),
            k4.wrapping_add(w4),
            k5.wrapping_add(w5),
            k6.wrapping_add(w6),
            k7.wrapping_add(w7),
        ],
        work,
    );
    let [k8, k9, k10, k11, k12, k13, k14, k15] = *hi_constants;
    let w8 = sha2::sha512_extend(8, words);
    let w9 = sha2::sha512_extend(9, words);
    let w10 = sha2::sha512_extend(10, words);
    let w11 = sha2::sha512_extend(11, words);
    let w12 = sha2::sha512_extend(12, words);
    let w13 = sha2::sha512_extend(13, words);
    let w14 = sha2::sha512_extend(14, words);
    let w15 = sha2::sha512_extend(15, words);
    group(
        &[
            k8.wrapping_add(w8),
            k9.wrapping_add(w9),
            k10.wrapping_add(w10),
            k11.wrapping_add(w11),
            k12.wrapping_add(w12),
            k13.wrapping_add(w13),
            k14.wrapping_add(w14),
            k15.wrapping_add(w15),
        ],
        work,
    );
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
