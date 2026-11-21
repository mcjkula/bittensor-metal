//! Bit-interleaved Keccak-f\[1600\] for 32-bit targets.
//!
//! Each 64-bit lane is bit-interleaved in place within `state` (low 32 bits hold the even bits
//! 0, 2, ..., 62; high 32 bits hold the odd bits 1, 3, ..., 63), turning every 64-bit lane
//! rotation into two 32-bit rotations while avoiding a second 200-byte state buffer on the stack.

use crate::cast;
use crate::hash::keccak;

/// Rounds of Keccak-f\[1600\].
const ROUNDS: usize = 24;

/// Returns the odd interleaved half of a round constant, asserting no even bit sits above bit 0.
const fn round_const_odd(lane: u64) -> u32 {
    let (even, odd) = to_interleaved_const(lane);
    assert!(even <= 1, "Keccak round constants have no even bit above bit 0");
    odd
}

/// Returns bit 0 (the sole even bit) of a round constant, shifted to bit `round`.
const fn round_const_even_bit(lane: u64, round: u32) -> u32 {
    let (even, _) = to_interleaved_const(lane);
    (even & 1).unbounded_shl(round)
}

/// Odd bit-interleaved halves of the 24 round constants (bits 1, 3, 7, 15, 31, 63).
const RC_ODD: [u32; ROUNDS] = {
    let [
        c0,
        c1,
        c2,
        c3,
        c4,
        c5,
        c6,
        c7,
        c8,
        c9,
        c10,
        c11,
        c12,
        c13,
        c14,
        c15,
        c16,
        c17,
        c18,
        c19,
        c20,
        c21,
        c22,
        c23,
    ] = keccak::ROUND_CONSTANTS;
    [
        round_const_odd(c0),
        round_const_odd(c1),
        round_const_odd(c2),
        round_const_odd(c3),
        round_const_odd(c4),
        round_const_odd(c5),
        round_const_odd(c6),
        round_const_odd(c7),
        round_const_odd(c8),
        round_const_odd(c9),
        round_const_odd(c10),
        round_const_odd(c11),
        round_const_odd(c12),
        round_const_odd(c13),
        round_const_odd(c14),
        round_const_odd(c15),
        round_const_odd(c16),
        round_const_odd(c17),
        round_const_odd(c18),
        round_const_odd(c19),
        round_const_odd(c20),
        round_const_odd(c21),
        round_const_odd(c22),
        round_const_odd(c23),
    ]
};

/// Bit `r` holds bit 0 (the sole even bit) of round `r`'s constant.
const RC_EVEN_BITS: u32 = {
    let [
        c0,
        c1,
        c2,
        c3,
        c4,
        c5,
        c6,
        c7,
        c8,
        c9,
        c10,
        c11,
        c12,
        c13,
        c14,
        c15,
        c16,
        c17,
        c18,
        c19,
        c20,
        c21,
        c22,
        c23,
    ] = keccak::ROUND_CONSTANTS;
    round_const_even_bit(c0, 0)
        | round_const_even_bit(c1, 1)
        | round_const_even_bit(c2, 2)
        | round_const_even_bit(c3, 3)
        | round_const_even_bit(c4, 4)
        | round_const_even_bit(c5, 5)
        | round_const_even_bit(c6, 6)
        | round_const_even_bit(c7, 7)
        | round_const_even_bit(c8, 8)
        | round_const_even_bit(c9, 9)
        | round_const_even_bit(c10, 10)
        | round_const_even_bit(c11, 11)
        | round_const_even_bit(c12, 12)
        | round_const_even_bit(c13, 13)
        | round_const_even_bit(c14, 14)
        | round_const_even_bit(c15, 15)
        | round_const_even_bit(c16, 16)
        | round_const_even_bit(c17, 17)
        | round_const_even_bit(c18, 18)
        | round_const_even_bit(c19, 19)
        | round_const_even_bit(c20, 20)
        | round_const_even_bit(c21, 21)
        | round_const_even_bit(c22, 22)
        | round_const_even_bit(c23, 23)
};

/// Unshuffles the 32 bits of `word` so bits `0..16` hold the even bits and `16..32` hold the odd
/// bits, via four delta-swaps.
const fn unshuffle32_const(mut word: u32) -> u32 {
    let mut delta = (word ^ (word >> 1_u32)) & 0x2222_2222;
    word ^= delta ^ (delta << 1_u32);
    delta = (word ^ (word >> 2_u32)) & 0x0C0C_0C0C;
    word ^= delta ^ (delta << 2_u32);
    delta = (word ^ (word >> 4_u32)) & 0x00F0_00F0;
    word ^= delta ^ (delta << 4_u32);
    delta = (word ^ (word >> 8_u32)) & 0x0000_FF00;
    word ^= delta ^ (delta << 8_u32);
    word
}

/// Out-of-line [`unshuffle32_const`] so both halves of a lane share one copy.
// reason: sharing one copy between low and high 32-bit halves saves ~60 bytes on Cortex-M33.
#[inline(never)]
fn unshuffle32(word: u32) -> u32 {
    unshuffle32_const(word)
}

/// Inverse of [`unshuffle32`]: interleaves bits `0..16` (even) with `16..32` (odd).
// reason: sharing one copy between low and high 32-bit halves saves ~60 bytes on Cortex-M33.
#[inline(never)]
fn shuffle32(mut word: u32) -> u32 {
    let mut delta = (word ^ (word >> 8_u32)) & 0x0000_FF00;
    word ^= delta ^ (delta << 8_u32);
    delta = (word ^ (word >> 4_u32)) & 0x00F0_00F0;
    word ^= delta ^ (delta << 4_u32);
    delta = (word ^ (word >> 2_u32)) & 0x0C0C_0C0C;
    word ^= delta ^ (delta << 2_u32);
    delta = (word ^ (word >> 1_u32)) & 0x2222_2222;
    word ^= delta ^ (delta << 1_u32);
    word
}

/// Compile-time bit-interleaving for [`ROUND_CONSTANTS`].
const fn to_interleaved_const(lane: u64) -> (u32, u32) {
    let lo = unshuffle32_const(cast::truncate_u64_to_u32(lane));
    let hi = unshuffle32_const(cast::truncate_u64_to_u32(lane >> u32::BITS));
    let even = (lo & 0x0000_FFFF) | (hi << 16_u32);
    let odd = (lo >> 16_u32) | (hi & 0xFFFF_0000);
    (even, odd)
}

/// Packs `(even, odd)` into one 64-bit word (`even` in the low 32 bits, `odd` in the high 32).
fn pack(even: u32, odd: u32) -> u64 {
    u64::from(even) | (u64::from(odd) << u32::BITS)
}

/// Unpacks `(even, odd)` from a packed 64-bit word.
const fn unpack(word: u64) -> (u32, u32) {
    (cast::truncate_u64_to_u32(word), cast::truncate_u64_to_u32(word >> u32::BITS))
}

/// Converts a 64-bit lane into its `(even, odd)` bit-interleaved 32-bit halves.
fn to_interleaved(lane: u64) -> (u32, u32) {
    let lo = unshuffle32(cast::truncate_u64_to_u32(lane));
    let hi = unshuffle32(cast::truncate_u64_to_u32(lane >> u32::BITS));
    let even = (lo & 0x0000_FFFF) | (hi << 16_u32);
    let odd = (lo >> 16_u32) | (hi & 0xFFFF_0000);
    (even, odd)
}

/// Converts `(even, odd)` bit-interleaved 32-bit halves back into a 64-bit lane.
fn from_interleaved(even: u32, odd: u32) -> u64 {
    let lo = shuffle32((even & 0x0000_FFFF) | (odd << 16_u32));
    let hi = shuffle32((even >> 16_u32) | (odd & 0xFFFF_0000));
    u64::from(lo) | (u64::from(hi) << u32::BITS)
}

/// Applies Keccak-f\[1600\] to `state` in place using bit-interleaved 32-bit halves packed inside
/// `state`.
// reason: one out-of-line copy shared across all 3 Keccak rates (72, 136, 168) and `f1600`.
#[inline(never)]
pub(crate) fn permute(state: &mut [u64; keccak::LANES]) {
    for lane in state.iter_mut() {
        let (even_word, odd_word) = to_interleaved(*lane);
        *lane = pack(even_word, odd_word);
    }

    for (round, &rc_odd) in RC_ODD.iter().enumerate() {
        theta_rho_pi(state);
        chi(state);
        if let Some(first) = state.first_mut() {
            let rc_even = (RC_EVEN_BITS.unbounded_shr(cast::truncate_usize_to_u32(round))) & 1;
            *first ^= pack(rc_even, rc_odd);
        }
    }

    for lane in state.iter_mut() {
        let (even_word, odd_word) = unpack(*lane);
        *lane = from_interleaved(even_word, odd_word);
    }
}

/// Chi over the packed bit-interleaved state, row by row, in place.
fn chi(state: &mut [u64; keccak::LANES]) {
    let (rows, _) = state.as_chunks_mut::<{ keccak::ROW_LANES }>();
    for row in rows {
        let [b0, b1, b2, b3, b4] = *row;
        *row =
            [b0 ^ (!b1 & b2), b1 ^ (!b2 & b3), b2 ^ (!b3 & b4), b3 ^ (!b4 & b0), b4 ^ (!b0 & b1)];
    }
}

/// One step of fused theta-XOR + rho-pi for an even 64-bit rotation `2 * rot`.
fn step_even(
    target: &mut u64,
    cur_e: &mut u32,
    cur_o: &mut u32,
    rot: u32,
    next_de: u32,
    next_do: u32,
) {
    let (old_e, old_o) = unpack(*target);
    *target = pack(cur_e.rotate_left(rot), cur_o.rotate_left(rot));
    *cur_e = old_e ^ next_de;
    *cur_o = old_o ^ next_do;
}

/// One step of fused theta-XOR + rho-pi for an odd 64-bit rotation `2 * rot + 1`.
fn step_odd(
    target: &mut u64,
    cur_e: &mut u32,
    cur_o: &mut u32,
    rot: u32,
    next_de: u32,
    next_do: u32,
) {
    let (old_e, old_o) = unpack(*target);
    *target = pack(cur_o.rotate_left(rot.wrapping_add(1)), cur_e.rotate_left(rot));
    *cur_e = old_e ^ next_de;
    *cur_o = old_o ^ next_do;
}

/// Computes the five even and odd theta column deltas `D[0..5]`.
fn theta_deltas(
    state: &[u64; keccak::LANES],
) -> ([u32; keccak::ROW_LANES], [u32; keccak::ROW_LANES]) {
    let mut columns = [0_u64; keccak::ROW_LANES];
    let (rows, _) = state.as_chunks::<{ keccak::ROW_LANES }>();
    for row in rows {
        // reason: both arrays hold `keccak::ROW_LANES` words.
        for (column, &lane) in columns.iter_mut().zip(row) {
            *column ^= lane;
        }
    }
    let [col0, col1, col2, col3, col4] = columns;
    let (ce0, co0) = unpack(col0);
    let (ce1, co1) = unpack(col1);
    let (ce2, co2) = unpack(col2);
    let (ce3, co3) = unpack(col3);
    let (ce4, co4) = unpack(col4);
    (
        [
            ce4 ^ co1.rotate_left(1),
            ce0 ^ co2.rotate_left(1),
            ce1 ^ co3.rotate_left(1),
            ce2 ^ co4.rotate_left(1),
            ce3 ^ co0.rotate_left(1),
        ],
        [co4 ^ ce1, co0 ^ ce2, co1 ^ ce3, co2 ^ ce4, co3 ^ ce0],
    )
}

/// Fused in-place theta, rho, and pi along the single 24-lane cycle starting from lane 1.
fn theta_rho_pi(state: &mut [u64; keccak::LANES]) {
    let ([de0, de1, de2, de3, de4], [do0, do1, do2, do3, do4]) = theta_deltas(state);
    let [
        s0,
        s1,
        s2,
        s3,
        s4,
        s5,
        s6,
        s7,
        s8,
        s9,
        s10,
        s11,
        s12,
        s13,
        s14,
        s15,
        s16,
        s17,
        s18,
        s19,
        s20,
        s21,
        s22,
        s23,
        s24,
    ] = state;

    *s0 ^= pack(de0, do0);
    let (init_e, init_o) = unpack(*s1);
    let mut ce = init_e ^ de1;
    let mut co = init_o ^ do1;
    step_odd(s10, &mut ce, &mut co, 0, de0, do0);
    step_odd(s7, &mut ce, &mut co, 1, de2, do2);
    step_even(s11, &mut ce, &mut co, 3, de1, do1);
    step_even(s17, &mut ce, &mut co, 5, de2, do2);
    step_odd(s18, &mut ce, &mut co, 7, de3, do3);
    step_odd(s3, &mut ce, &mut co, 10, de3, do3);
    step_even(s5, &mut ce, &mut co, 14, de0, do0);
    step_even(s16, &mut ce, &mut co, 18, de1, do1);
    step_odd(s8, &mut ce, &mut co, 22, de3, do3);
    step_odd(s21, &mut ce, &mut co, 27, de1, do1);
    step_even(s24, &mut ce, &mut co, 1, de4, do4);
    step_even(s4, &mut ce, &mut co, 7, de4, do4);
    step_odd(s15, &mut ce, &mut co, 13, de0, do0);
    step_odd(s23, &mut ce, &mut co, 20, de3, do3);
    step_even(s19, &mut ce, &mut co, 28, de4, do4);
    step_even(s13, &mut ce, &mut co, 4, de3, do3);
    step_odd(s12, &mut ce, &mut co, 12, de2, do2);
    step_odd(s2, &mut ce, &mut co, 21, de2, do2);
    step_even(s20, &mut ce, &mut co, 31, de0, do0);
    step_even(s14, &mut ce, &mut co, 9, de4, do4);
    step_odd(s22, &mut ce, &mut co, 19, de2, do2);
    step_odd(s9, &mut ce, &mut co, 30, de4, do4);
    step_even(s6, &mut ce, &mut co, 10, de1, do1);
    *s1 = pack(ce.rotate_left(22), co.rotate_left(22));
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;
    use crate::hash::keccak::permute64;

    #[test]
    fn interleave_round_trips_and_matches_rotations() {
        let mut random = SplitMix64::new(0x4B45_4343_414B_3332);
        for _ in 0_u32..1_000 {
            let value = random.draw();
            let (even_word, odd_word) = to_interleaved(value);
            assert_eq!(from_interleaved(even_word, odd_word), value);
            for rot in 0_u32..64 {
                let expected = value.rotate_left(rot);
                let (rot_even, rot_odd) = if (rot & 1) == 0 {
                    (even_word.rotate_left(rot >> 1_u32), odd_word.rotate_left(rot >> 1_u32))
                } else {
                    (odd_word.rotate_left((rot >> 1_u32) + 1), even_word.rotate_left(rot >> 1_u32))
                };
                assert_eq!(from_interleaved(rot_even, rot_odd), expected, "rot {rot}");
            }
        }
    }

    #[test]
    fn permute32_agrees_with_permute64_on_edges_and_one_thousand_states() {
        let mut zero32 = [0_u64; keccak::LANES];
        let mut zero64 = [0_u64; keccak::LANES];
        permute(&mut zero32);
        permute64::permute(&mut zero64);
        assert_eq!(zero32, zero64);

        let mut ones32 = [u64::MAX; keccak::LANES];
        let mut ones64 = [u64::MAX; keccak::LANES];
        permute(&mut ones32);
        permute64::permute(&mut ones64);
        assert_eq!(ones32, ones64);

        let mut random = SplitMix64::new(0x4B45_4343_414B_4632);
        for _ in 0_u32..1_000 {
            let mut state32 = [0_u64; keccak::LANES];
            for lane in &mut state32 {
                *lane = random.draw();
            }
            let mut state64 = state32;
            permute(&mut state32);
            permute64::permute(&mut state64);
            assert_eq!(state32, state64);
        }
    }
}
