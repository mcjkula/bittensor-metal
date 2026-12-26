//! Keccak-f\[1600\] in native 64-bit lanes for 64-bit targets (and the portable reference twin).
//!
//! Uses a two-round ping-pong (`state -> scratch -> state`) that fuses theta, rho, pi, chi, and
//! iota in a single pass per round with zero full-state copies between rounds.

use crate::hash::keccak;
use crate::wipe;

/// Keccak-f\[1600\] for public inputs, leaving the round-23 scratch buffer unwiped.
pub(crate) fn permute(state: &mut [u64; keccak::LANES]) {
    let mut scratch = [0_u64; keccak::LANES];
    permute_with(state, &mut scratch);
}

/// Keccak-f\[1600\] for secret inputs, wiping the invertible round-23 scratch buffer before
/// returning.
pub(crate) fn permute_secret(state: &mut [u64; keccak::LANES]) {
    let mut scratch = [0_u64; keccak::LANES];
    permute_with(state, &mut scratch);
    wipe::u64s(&mut scratch);
}

/// Runs 12 ping-pong pairs of fused rounds using `scratch`, with lane complementing on non-BMI1
/// `x86_64` targets.
fn permute_with(state: &mut [u64; keccak::LANES], scratch: &mut [u64; keccak::LANES]) {
    if cfg!(all(target_arch = "x86_64", not(target_feature = "bmi1"))) {
        permute_complemented(state, scratch);
    } else {
        permute_standard(state, scratch);
    }
}

/// Standard 12-pair ping-pong Keccak-f\[1600\] using native `and-not` (`bic` / `andn`).
fn permute_standard(state: &mut [u64; keccak::LANES], scratch: &mut [u64; keccak::LANES]) {
    let (pairs, _) = keccak::ROUND_CONSTANTS.as_chunks::<2>();
    // reason: 12 pairs of round constants cover all 24 rounds.
    for &[rc0, rc1] in pairs {
        fused_round(state, scratch, rc0);
        fused_round(scratch, state, rc1);
    }
}

/// Lane-complemented 12-pair ping-pong Keccak-f\[1600\] complementing lanes `{1, 2, 8, 12, 17, 20}`
/// to cut 25 NOT instructions per round down to 8 on targets without `andn`.
fn permute_complemented(state: &mut [u64; keccak::LANES], scratch: &mut [u64; keccak::LANES]) {
    toggle_complemented_lanes(state);
    let (pairs, _) = keccak::ROUND_CONSTANTS.as_chunks::<2>();
    // reason: 12 pairs of round constants cover all 24 rounds.
    for &[rc0, rc1] in pairs {
        fused_round_complemented(state, scratch, rc0);
        fused_round_complemented(scratch, state, rc1);
    }
    toggle_complemented_lanes(state);
}

/// Complements lanes `{1, 2, 8, 12, 17, 20}` of `state` in place.
const fn toggle_complemented_lanes(state: &mut [u64; keccak::LANES]) {
    state[1] = !state[1];
    state[2] = !state[2];
    state[8] = !state[8];
    state[12] = !state[12];
    state[17] = !state[17];
    state[20] = !state[20];
}

/// Computes the five theta column deltas from `source`.
const fn theta_deltas(source: &[u64; keccak::LANES]) -> [u64; keccak::ROW_LANES] {
    let c0 = source[0] ^ source[5] ^ source[10] ^ source[15] ^ source[20];
    let c1 = source[1] ^ source[6] ^ source[11] ^ source[16] ^ source[21];
    let c2 = source[2] ^ source[7] ^ source[12] ^ source[17] ^ source[22];
    let c3 = source[3] ^ source[8] ^ source[13] ^ source[18] ^ source[23];
    let c4 = source[4] ^ source[9] ^ source[14] ^ source[19] ^ source[24];
    [
        c4 ^ c1.rotate_left(1),
        c0 ^ c2.rotate_left(1),
        c1 ^ c3.rotate_left(1),
        c2 ^ c4.rotate_left(1),
        c3 ^ c0.rotate_left(1),
    ]
}

/// Applies the standard Keccak chi step to a five-lane row.
const fn chi_row(row: &[u64; keccak::ROW_LANES]) -> [u64; keccak::ROW_LANES] {
    let [b0, b1, b2, b3, b4] = *row;
    [b0 ^ (!b1 & b2), b1 ^ (!b2 & b3), b2 ^ (!b3 & b4), b3 ^ (!b4 & b0), b4 ^ (!b0 & b1)]
}

/// Computes one full Keccak-f\[1600\] round (theta, rho, pi, chi, iota) from `source` into
/// `target`.
fn fused_round(
    source: &[u64; keccak::LANES],
    target: &mut [u64; keccak::LANES],
    round_constant: u64,
) {
    let [d0, d1, d2, d3, d4] = theta_deltas(source);
    let [e0, e1, e2, e3, e4] = chi_row(&[
        source[0] ^ d0,
        (source[6] ^ d1).rotate_left(44),
        (source[12] ^ d2).rotate_left(43),
        (source[18] ^ d3).rotate_left(21),
        (source[24] ^ d4).rotate_left(14),
    ]);
    let [e5, e6, e7, e8, e9] = chi_row(&[
        (source[3] ^ d3).rotate_left(28),
        (source[9] ^ d4).rotate_left(20),
        (source[10] ^ d0).rotate_left(3),
        (source[16] ^ d1).rotate_left(45),
        (source[22] ^ d2).rotate_left(61),
    ]);
    let [e10, e11, e12, e13, e14] = chi_row(&[
        (source[1] ^ d1).rotate_left(1),
        (source[7] ^ d2).rotate_left(6),
        (source[13] ^ d3).rotate_left(25),
        (source[19] ^ d4).rotate_left(8),
        (source[20] ^ d0).rotate_left(18),
    ]);
    let [e15, e16, e17, e18, e19] = chi_row(&[
        (source[4] ^ d4).rotate_left(27),
        (source[5] ^ d0).rotate_left(36),
        (source[11] ^ d1).rotate_left(10),
        (source[17] ^ d2).rotate_left(15),
        (source[23] ^ d3).rotate_left(56),
    ]);
    let [e20, e21, e22, e23, e24] = chi_row(&[
        (source[2] ^ d2).rotate_left(62),
        (source[8] ^ d3).rotate_left(55),
        (source[14] ^ d4).rotate_left(39),
        (source[15] ^ d0).rotate_left(41),
        (source[21] ^ d1).rotate_left(2),
    ]);
    *target = [
        e0 ^ round_constant,
        e1,
        e2,
        e3,
        e4,
        e5,
        e6,
        e7,
        e8,
        e9,
        e10,
        e11,
        e12,
        e13,
        e14,
        e15,
        e16,
        e17,
        e18,
        e19,
        e20,
        e21,
        e22,
        e23,
        e24,
    ];
}

/// Applies the complemented chi step to each of the five rows for `{1, 2, 8, 12, 17, 20}`.
const fn chi_comp_row0(
    row: &[u64; keccak::ROW_LANES],
    round_constant: u64,
) -> [u64; keccak::ROW_LANES] {
    let [b0, b1, b2, b3, b4] = *row;
    [
        b0 ^ (b1 | b2) ^ round_constant,
        b1 ^ (!b2 | b3),
        b2 ^ (b3 & b4),
        b3 ^ (b4 | b0),
        b4 ^ (b0 & b1),
    ]
}

/// Complemented chi step for row 1.
const fn chi_comp_row1(row: &[u64; keccak::ROW_LANES]) -> [u64; keccak::ROW_LANES] {
    let [b0, b1, b2, b3, b4] = *row;
    [b0 ^ (b1 | b2), b1 ^ (b2 & b3), b2 ^ (b3 | !b4), b3 ^ (b4 | b0), b4 ^ (b0 & b1)]
}

/// Complemented chi step for row 2.
const fn chi_comp_row2(row: &[u64; keccak::ROW_LANES]) -> [u64; keccak::ROW_LANES] {
    let [b0, b1, b2, b3, b4] = *row;
    [b0 ^ (b1 | b2), b1 ^ (b2 & b3), b2 ^ (!b3 & b4), !(b3 ^ (b4 | b0)), b4 ^ (b0 & b1)]
}

/// Complemented chi step for row 3.
const fn chi_comp_row3(row: &[u64; keccak::ROW_LANES]) -> [u64; keccak::ROW_LANES] {
    let [b0, b1, b2, b3, b4] = *row;
    [b0 ^ (b1 & b2), b1 ^ (b2 | b3), b2 ^ (!b3 | b4), !(b3 ^ (b4 & b0)), b4 ^ (b0 | b1)]
}

/// Complemented chi step for row 4.
const fn chi_comp_row4(row: &[u64; keccak::ROW_LANES]) -> [u64; keccak::ROW_LANES] {
    let [b0, b1, b2, b3, b4] = *row;
    [b0 ^ (!b1 & b2), !(b1 ^ (b2 | b3)), b2 ^ (b3 & b4), b3 ^ (b4 | b0), b4 ^ (b0 & b1)]
}

/// Computes one Keccak-f\[1600\] round in the `{1, 2, 8, 12, 17, 20}` complemented representation.
fn fused_round_complemented(
    source: &[u64; keccak::LANES],
    target: &mut [u64; keccak::LANES],
    round_constant: u64,
) {
    let [d0, d1, d2, d3, d4] = theta_deltas(source);
    let [e0, e1, e2, e3, e4] = chi_comp_row0(
        &[
            source[0] ^ d0,
            (source[6] ^ d1).rotate_left(44),
            (source[12] ^ d2).rotate_left(43),
            (source[18] ^ d3).rotate_left(21),
            (source[24] ^ d4).rotate_left(14),
        ],
        round_constant,
    );
    let [e5, e6, e7, e8, e9] = chi_comp_row1(&[
        (source[3] ^ d3).rotate_left(28),
        (source[9] ^ d4).rotate_left(20),
        (source[10] ^ d0).rotate_left(3),
        (source[16] ^ d1).rotate_left(45),
        (source[22] ^ d2).rotate_left(61),
    ]);
    let [e10, e11, e12, e13, e14] = chi_comp_row2(&[
        (source[1] ^ d1).rotate_left(1),
        (source[7] ^ d2).rotate_left(6),
        (source[13] ^ d3).rotate_left(25),
        (source[19] ^ d4).rotate_left(8),
        (source[20] ^ d0).rotate_left(18),
    ]);
    let [e15, e16, e17, e18, e19] = chi_comp_row3(&[
        (source[4] ^ d4).rotate_left(27),
        (source[5] ^ d0).rotate_left(36),
        (source[11] ^ d1).rotate_left(10),
        (source[17] ^ d2).rotate_left(15),
        (source[23] ^ d3).rotate_left(56),
    ]);
    let [e20, e21, e22, e23, e24] = chi_comp_row4(&[
        (source[2] ^ d2).rotate_left(62),
        (source[8] ^ d3).rotate_left(55),
        (source[14] ^ d4).rotate_left(39),
        (source[15] ^ d0).rotate_left(41),
        (source[21] ^ d1).rotate_left(2),
    ]);
    *target = [
        e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15, e16, e17, e18, e19,
        e20, e21, e22, e23, e24,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_complemented_permute_matches_standard() {
        let mut standard = [0_u64; keccak::LANES];
        for (index, lane) in standard.iter_mut().enumerate() {
            *lane = 0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(u64::try_from(index).unwrap() + 1);
        }
        let mut complemented = standard;
        let mut secret = standard;
        let mut scratch = [0_u64; keccak::LANES];
        permute_standard(&mut standard, &mut scratch);
        permute_complemented(&mut complemented, &mut scratch);
        permute_secret(&mut secret);
        assert_eq!(standard, complemented);
        assert_eq!(standard, secret);
    }
}
