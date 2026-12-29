//! The optimal ate pairing of BLS12-381, as arkworks computes it.
//!
//! The Miller loop runs over the bits of the curve parameter with lines in
//! homogeneous projective coordinates, and the final exponentiation is that
//! of Fuentes-Castaneda, Knapp and Rodriguez-Henriquez with compressed
//! cyclotomic squaring.

use core::{fmt, mem};

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::bls12_381::field::{self, Fp, InverseError};
use crate::bls12_381::fp2::Fp2;
use crate::bls12_381::fp6::Fp6;
use crate::bls12_381::fp12::{self, Fp12};
use crate::bls12_381::group::{g1, g2};
use crate::bls12_381::jacobian::{SecretField as _, TimingArithmetic as _};

/// Elements of Fp2 in the scratch of the pairing.
const FP2_VALUES: usize = 8;

/// Elements of Fp12 in the scratch of the pairing.
const FP12_VALUES: usize = 4;

/// Elements of Fp2 that the fraction of a decompression works in.
const FRACTION_TEMPORARIES: usize = 4;

/// Elements of Fp2 that the completion of a decompression works in.
const FINISH_TEMPORARIES: usize = 4;

/// Elements of Fp2 that the square of one pair of a cyclotomic square works in.
const PAIR_TEMPORARIES: usize = 3;

/// The bits of the curve parameter below its top bit, which the Miller loop runs down.
const MILLER_BITS: u32 = 63;

const _: () = assert!(
    field::CURVE_PARAMETER >> MILLER_BITS == 1
        && (field::CURVE_PARAMETER >> (MILLER_BITS - 1)) & 1 == 1,
    "The top two bits of the curve parameter are set."
);

/// Compressed squarings from an element to its power `2^15`, the lowest set bit of x / 2.
const FIRST_SQUARINGS: u32 = 15;

/// Compressed squarings from the power `2^15` to `2^47`, the next set bit of x / 2.
const SECOND_SQUARINGS: u32 = 32;

/// Squarings from the power `2^47` to each of the remaining set bits of x / 2: `2^56`, `2^59`,
/// `2^61` and `2^62`.
const DENSE_SQUARINGS: [u32; 4] = [9, 3, 2, 1];

const _: () = {
    let [third_run, fourth_run, fifth_run, sixth_run] = DENSE_SQUARINGS;
    let first = FIRST_SQUARINGS;
    let second = first + SECOND_SQUARINGS;
    let third = second + third_run;
    let fourth = third + fourth_run;
    let fifth = fourth + fifth_run;
    let sixth = fifth + sixth_run;
    let half = 1_u64.unbounded_shl(first)
        | 1_u64.unbounded_shl(second)
        | 1_u64.unbounded_shl(third)
        | 1_u64.unbounded_shl(fourth)
        | 1_u64.unbounded_shl(fifth)
        | 1_u64.unbounded_shl(sixth);
    assert!(
        half == field::CURVE_PARAMETER >> 1_u32,
        "The squaring runs of exp_by_x end at the set bits of x / 2."
    );
};

/// The coefficient `gamma_1,1` of the Frobenius map of Fp12, in Montgomery form.
const FROBENIUS_1_COEFFICIENT: Fp2 = Fp2 {
    c0: Fp::from_montgomery(&[
        0x0708_9552_B319_D465,
        0xC669_5F92_B50A_8313,
        0x97E8_3CCC_D117_228F,
        0xA35B_AECA_B2DC_29EE,
        0x1CE3_93EA_5DAA_CE4D,
        0x08F2_220F_B0FB_66EB,
    ]),
    c1: Fp::from_montgomery(&[
        0xB2F6_6AAD_4CE5_D646,
        0x5842_A06B_FC49_7CEC,
        0xCF48_95D4_2599_D394,
        0xC11B_9CBA_40A8_E8D0,
        0x2E38_13CB_E5A0_DE89,
        0x110E_EFDA_8884_7FAF,
    ]),
};

/// The coefficient `gamma_2,1` of the square of the Frobenius map of Fp12, in Montgomery form.
const FROBENIUS_2_COEFFICIENT: Fp = Fp::from_montgomery(&[
    0xECFB_361B_798D_BA3A,
    0xC100_DDB8_9186_5A2C,
    0x0EC0_8FF1_232B_DA8E,
    0xD5C1_3CC6_F1CA_4721,
    0x4722_2A47_BF7B_5C04,
    0x0110_F184_E51C_5F59,
]);

/// The coefficient of v of the Frobenius map of Fp6, in Montgomery form.
const FROBENIUS_6_1_C1: Fp2 = Fp2 {
    c0: Fp::ZERO,
    c1: Fp::from_montgomery(&[
        0xCD03_C9E4_8671_F071,
        0x5DAB_2246_1FCD_A5D2,
        0x5870_42AF_D385_1B95,
        0x8EB6_0EBE_01BA_CB9E,
        0x03F9_7D6E_83D0_50D2,
        0x18F0_2065_5463_8741,
    ]),
};

/// The coefficient of v^2 of the Frobenius map of Fp6.
const FROBENIUS_6_1_C2: Fp = g2::PSI_X.c1;

/// The coefficient of v of the square of the Frobenius map of Fp6.
const FROBENIUS_6_2_C1: Fp = g1::BETA;

/// The coefficient of v^2 of the square of the Frobenius map of Fp6.
const FROBENIUS_6_2_C2: Fp = FROBENIUS_6_1_C1.c1;

/// The three coefficients of a line of the Miller loop, as arkworks names them.
#[derive(Debug, Clone, Copy)]
pub struct EllCoeff {
    /// The coefficient of 1.
    pub c0: Fp2,
    /// The coefficient of v, scaled by x of the G1 point.
    pub c1: Fp2,
    /// The coefficient of v w, scaled by y of the G1 point.
    pub c2: Fp2,
}

/// The scratch of a pairing.
#[clippy::has_significant_drop]
pub struct SecretScratch {
    /// The coefficients of the current line.
    coefficient: EllCoeff,
    /// The scratch of the Miller loop and the final exponentiation.
    work: PairingScratch,
}

// laws: unverified -- derived Debug formats inner unverified Work scratch state
/// The Miller and final exponentiation values and the rest of the scratch.
#[derive(Debug)]
struct PairingScratch {
    /// The values in Fp12; the result is in the first.
    values: [Fp12; FP12_VALUES],
    /// The rest of the scratch.
    work: Work,
}

// laws: unverified -- derived Debug formats inner unverified fp12 SecretScratch
/// The scratch of the steps of the pairing below Fp12.
#[derive(Debug)]
struct Work {
    /// The intermediate values in Fp2.
    fp2_values: [Fp2; FP2_VALUES],
    /// The running point of G2.
    homogeneous: Homogeneous,
    /// The scratch of the products and inversions in Fp12.
    fp12: fp12::SecretScratch,
    /// The selection conditions of a decompression and of the infinity check.
    flags: Flags,
}

/// The selection conditions.
#[derive(Debug)]
struct Flags {
    /// Whether c1.c0 is zero.
    c1_c0_zero: u64,
    /// Whether c0.c2 is zero.
    c0_c2_zero: u64,
    /// The combined condition.
    condition: u64,
}

/// A point (X, Y, Z) of G2 that stands for (X / Z, Y / Z).
#[derive(Debug)]
#[expect(clippy::min_ident_chars, reason = "x, y and z are the projective coordinates X, Y and Z")]
struct Homogeneous {
    /// X.
    x: Fp2,
    /// Y.
    y: Fp2,
    /// Z.
    z: Fp2,
}

impl SecretScratch {
    /// Scratch of zeros.
    pub const ZERO: Self = Self {
        coefficient: EllCoeff { c0: Fp2::ZERO, c1: Fp2::ZERO, c2: Fp2::ZERO },
        work: PairingScratch {
            values: [Fp12::ZERO; FP12_VALUES],
            work: Work {
                fp2_values: [Fp2::ZERO; FP2_VALUES],
                homogeneous: Homogeneous { x: Fp2::ZERO, y: Fp2::ZERO, z: Fp2::ZERO },
                fp12: fp12::SecretScratch::ZERO,
                flags: Flags { c1_c0_zero: 0, c0_c2_zero: 0, condition: 0 },
            },
        },
    };

    /// The value of the last pairing.
    #[must_use]
    pub const fn value(&self) -> &Fp12 {
        let [first, ..] = &self.work.values;
        first
    }

    /// The value of the last pairing, and the scratch that encodes it.
    pub(crate) const fn value_and_fp12(&mut self) -> (&Fp12, &mut fp12::SecretScratch) {
        let [first, ..] = &self.work.values;
        (first, &mut self.work.work.fp12)
    }
}

impl Zeroize for SecretScratch {
    // laws: unverified -- wipes pairing scratch state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.coefficient.zeroize();
        for value in &mut self.work.values {
            value.zeroize();
        }
        let Work { fp2_values, homogeneous, fp12, flags } = &mut self.work.work;
        for value in fp2_values {
            value.zeroize();
        }
        homogeneous.x.zeroize();
        homogeneous.y.zeroize();
        homogeneous.z.zeroize();
        fp12.zeroize();
        flags.c1_c0_zero.zeroize();
        flags.c0_c2_zero.zeroize();
        flags.condition.zeroize();
    }
}

impl Drop for SecretScratch {
    // laws: unverified -- wipes pairing scratch state on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecretScratch {}

impl fmt::Debug for SecretScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretScratch(<redacted>)")
    }
}

impl Zeroize for EllCoeff {
    // laws: unverified -- wipes Miller line coefficients through foreign zeroize crate
    fn zeroize(&mut self) {
        self.c0.zeroize();
        self.c1.zeroize();
        self.c2.zeroize();
    }
}

// laws: unverified -- runs optimal ate pairing under bittensor_timing timing barrier
/// Writes e(p, q) into the scratch, whose value it becomes.
// reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
#[inline(never)]
#[expect(
    clippy::min_ident_chars,
    reason = "p and q are the points of a pairing, as arkworks names them"
)]
pub fn pair_secret(
    p: &g1::Point,
    q: &g2::Point,
    scratch: &mut SecretScratch,
) -> Result<(), InverseError> {
    let _timing_guard = DataIndependentTiming::enable();
    fused_miller(p, q, &mut scratch.coefficient, &mut scratch.work);
    final_exponent(&mut scratch.work)
}

// laws: unverified -- runs multi-Miller pairing under bittensor_timing timing barrier
/// Returns whether `e(left_p, left_q)` equals `e(right_p, right_q)`, by one shared two-pair
/// Miller loop (sharing all 63 `Fp12` squarings) and one final exponentiation.
// reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
#[inline(never)]
pub fn equal_pairs(
    left_p: &g1::Point,
    left_q: &g2::Point,
    right_p: &g1::Point,
    right_q: &g2::Point,
    scratch: &mut SecretScratch,
) -> Result<bool, InverseError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut negated_right = *right_p;
    negated_right.y = negated_right.y.neg_in_timing();
    if left_p.infinity || left_q.infinity {
        fused_miller(&negated_right, right_q, &mut scratch.coefficient, &mut scratch.work);
    } else if right_p.infinity || right_q.infinity {
        fused_miller(left_p, left_q, &mut scratch.coefficient, &mut scratch.work);
    } else {
        multi_miller_2(
            left_p,
            left_q,
            &negated_right,
            right_q,
            &mut scratch.coefficient,
            &mut scratch.work,
        );
    }
    final_exponent(&mut scratch.work)?;
    Ok(Fp12::ONE.eql(scratch.value()))
}

/// Writes the line coefficients of the doubling of `value` into `output` and doubles `value`,
/// for a caller holding the timing mode.
// reason: compiles 1 copy of doubling as a barrier for unknown operands.
#[inline(never)]
fn homogeneous_double(
    values: &mut [Fp2; FP2_VALUES],
    value: &mut Homogeneous,
    output: &mut EllCoeff,
) {
    let [v0, v1, v2, v3, v4, v5, v6, v7] = values;
    Fp2::mul_into_in_timing(&value.x, &value.y, v7);
    Fp2::div2_into_in_timing(v7, v0);
    Fp2::square_into_in_timing(&value.x, v7);
    Fp2::add_into_in_timing(v7, v7, v6);
    Fp2::add_into_in_timing(v6, v7, &mut output.c1);
    Fp2::square_into_in_timing(&value.y, v1);
    Fp2::square_into_in_timing(&value.z, v2);
    Fp2::add_into_in_timing(&value.y, &value.z, v6);
    Fp2::square_into_in_timing(v6, v7);
    Fp2::add_into_in_timing(v1, v2, v6);
    Fp2::sub_into_in_timing(v7, v6, v3);
    Fp2::neg_into_in_timing(v3, &mut output.c2);
    Fp2::mul_into_in_timing(v1, v3, &mut value.z);
    Fp2::add_into_in_timing(v2, v2, v6);
    Fp2::add_into_in_timing(v6, v2, v7);
    Fp2::mul_by_nonresidue_into_in_timing(v7, v6);
    Fp2::add_into_in_timing(v6, v6, v7);
    Fp2::add_into_in_timing(v7, v7, v2);
    Fp2::sub_into_in_timing(v2, v1, &mut output.c0);
    Fp2::add_into_in_timing(v2, v2, v6);
    Fp2::add_into_in_timing(v6, v2, v3);
    Fp2::sub_into_in_timing(v1, v3, v6);
    Fp2::mul_into_in_timing(v0, v6, &mut value.x);
    Fp2::add_into_in_timing(v1, v3, v6);
    Fp2::div2_into_in_timing(v6, v4);
    Fp2::square_into_in_timing(v4, v5);
    Fp2::square_into_in_timing(v2, v6);
    Fp2::add_into_in_timing(v6, v6, v7);
    Fp2::add_into_in_timing(v7, v6, v4);
    Fp2::sub_into_in_timing(v5, v4, &mut value.y);
}

/// Writes the line coefficients of the addition of `q` to `value` into `output` and adds `q`,
/// for a caller holding the timing mode.
// reason: compiles 1 copy of addition as a barrier for unknown operands.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "q is the G2 point of a pairing, as arkworks names it")]
fn homogeneous_add(
    q: &g2::Point,
    values: &mut [Fp2; FP2_VALUES],
    value: &mut Homogeneous,
    output: &mut EllCoeff,
) {
    let [v0, v1, v2, v3, v4, v5, v6, v7] = values;
    Fp2::mul_into_in_timing(&q.y, &value.z, v7);
    Fp2::sub_into_in_timing(&value.y, v7, v0);
    Fp2::mul_into_in_timing(&q.x, &value.z, v7);
    Fp2::sub_into_in_timing(&value.x, v7, v1);
    Fp2::square_into_in_timing(v0, v2);
    Fp2::square_into_in_timing(v1, v3);
    Fp2::mul_into_in_timing(v1, v3, v4);
    Fp2::mul_into_in_timing(&value.z, v2, v5);
    Fp2::mul_into_in_timing(&value.x, v3, v2);
    Fp2::add_into_in_timing(v2, v2, v6);
    Fp2::add_into_in_timing(v4, v5, v7);
    Fp2::sub_into_in_timing(v7, v6, v3);
    Fp2::mul_into_in_timing(v1, v3, &mut value.x);
    Fp2::sub_into_in_timing(v2, v3, v5);
    Fp2::mul_into_in_timing(v0, v5, v6);
    Fp2::mul_into_in_timing(v4, &value.y, v7);
    Fp2::sub_into_in_timing(v6, v7, &mut value.y);
    Fp2::mul_into_in_timing(&value.z, v4, v7);
    value.z = *v7;
    Fp2::mul_into_in_timing(v0, &q.x, v6);
    Fp2::mul_into_in_timing(v1, &q.y, v7);
    Fp2::sub_into_in_timing(v6, v7, &mut output.c0);
    Fp2::neg_into_in_timing(v0, &mut output.c1);
    output.c2 = *v1;
}

/// Initializes `output` directly from the first sparse line at `bit = 62`, avoiding a redundant
/// `Fp12::ONE` squaring and sparse multiplication.
#[expect(clippy::min_ident_chars, reason = "p is the G1 point of a pairing, as arkworks names it")]
fn init_from_line(coefficient: &EllCoeff, p: &g1::Point, output: &mut Fp12) {
    *output = Fp12::ZERO;
    output.c0.c0 = coefficient.c0;
    Fp2::mul_by_fp_into_in_timing(&coefficient.c1, &p.x, &mut output.c0.c1);
    Fp2::mul_by_fp_into_in_timing(&coefficient.c2, &p.y, &mut output.c1.c1);
}

/// Writes the Miller value of (p, q) into the first value, or one when either point is the point
/// at infinity.
#[expect(
    clippy::min_ident_chars,
    reason = "p and q are the points of a pairing, as arkworks names them"
)]
fn fused_miller(
    p: &g1::Point,
    q: &g2::Point,
    coefficient: &mut EllCoeff,
    scratch: &mut PairingScratch,
) {
    let PairingScratch { values: [first, second, ..], work } = scratch;
    // Start in `second` so an odd number of bit-addition swaps lands directly in `first`.
    let mut current = second;
    let mut next = first;
    let mut in_second = true;
    work.homogeneous.x = q.x;
    work.homogeneous.y = q.y;
    work.homogeneous.z = Fp2::ONE;

    // First iteration (`bit = 62`, which is set in `CURVE_PARAMETER`): initialize `current`
    // directly from the doubling line, then absorb the addition line.
    homogeneous_double(&mut work.fp2_values, &mut work.homogeneous, coefficient);
    init_from_line(coefficient, p, current);
    homogeneous_add(q, &mut work.fp2_values, &mut work.homogeneous, coefficient);
    mul_sparse_into(current, coefficient, p, &mut work.fp2_values, next);
    mem::swap(&mut current, &mut next);
    in_second = !in_second;

    for bit in (0..(MILLER_BITS - 1)).rev() {
        homogeneous_double(&mut work.fp2_values, &mut work.homogeneous, coefficient);
        Fp12::square_into_in_timing(current, &mut work.fp12, next);
        mul_sparse_into(next, coefficient, p, &mut work.fp2_values, current);
        if field::CURVE_PARAMETER.wrapping_shr(bit) & 1 == 1 {
            homogeneous_add(q, &mut work.fp2_values, &mut work.homogeneous, coefficient);
            mul_sparse_into(current, coefficient, p, &mut work.fp2_values, next);
            mem::swap(&mut current, &mut next);
            in_second = !in_second;
        }
    }
    current.conjugate_assign_in_timing();
    *next = Fp12::ONE;
    work.flags.condition = combine_infinity(p, q);
    current.select_assign_in_timing(work.flags.condition, next);
    if in_second {
        *next = *current;
    }
}

/// Writes the product of Miller values of two finite pairs `(left_p, left_q)` and
/// `(right_p, right_q)` into the first value, sharing all 63 `Fp12` squarings.
fn multi_miller_2(
    left_p: &g1::Point,
    left_q: &g2::Point,
    right_p: &g1::Point,
    right_q: &g2::Point,
    coefficient: &mut EllCoeff,
    scratch: &mut PairingScratch,
) {
    let PairingScratch { values: [first, second, ..], work } = scratch;
    // Start in `second` so 63 swaps (1 at bit 62 + 62 loop steps) land directly in `first`.
    let mut current = second;
    let mut next = first;
    let mut in_second = true;
    work.homogeneous = Homogeneous { x: left_q.x, y: left_q.y, z: Fp2::ONE };
    let mut right_t = Homogeneous { x: right_q.x, y: right_q.y, z: Fp2::ONE };

    // First iteration (`bit = 62`, set in `CURVE_PARAMETER`): initialize directly from left's
    // doubling line, multiply right's doubling line, then absorb both addition lines.
    homogeneous_double(&mut work.fp2_values, &mut work.homogeneous, coefficient);
    init_from_line(coefficient, left_p, current);
    homogeneous_double(&mut work.fp2_values, &mut right_t, coefficient);
    mul_sparse_into(current, coefficient, right_p, &mut work.fp2_values, next);
    homogeneous_add(left_q, &mut work.fp2_values, &mut work.homogeneous, coefficient);
    mul_sparse_into(next, coefficient, left_p, &mut work.fp2_values, current);
    homogeneous_add(right_q, &mut work.fp2_values, &mut right_t, coefficient);
    mul_sparse_into(current, coefficient, right_p, &mut work.fp2_values, next);
    mem::swap(&mut current, &mut next);
    in_second = !in_second;

    for bit in (0..(MILLER_BITS - 1)).rev() {
        Fp12::square_into_in_timing(current, &mut work.fp12, next);
        homogeneous_double(&mut work.fp2_values, &mut work.homogeneous, coefficient);
        mul_sparse_into(next, coefficient, left_p, &mut work.fp2_values, current);
        homogeneous_double(&mut work.fp2_values, &mut right_t, coefficient);
        mul_sparse_into(current, coefficient, right_p, &mut work.fp2_values, next);
        if field::CURVE_PARAMETER.wrapping_shr(bit) & 1 == 1 {
            homogeneous_add(left_q, &mut work.fp2_values, &mut work.homogeneous, coefficient);
            mul_sparse_into(next, coefficient, left_p, &mut work.fp2_values, current);
            homogeneous_add(right_q, &mut work.fp2_values, &mut right_t, coefficient);
            mul_sparse_into(current, coefficient, right_p, &mut work.fp2_values, next);
        }
        mem::swap(&mut current, &mut next);
        in_second = !in_second;
    }
    current.conjugate_assign_in_timing();
    if in_second {
        *next = *current;
    }
}

/// Writes `value` times the line of `coefficient` at p into `output`, for a caller holding DIT.
// reason: compiles 1 copy of sparse multiplication as a barrier for unknown operands.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "p is the G1 point of a pairing, as arkworks names it")]
fn mul_sparse_into(
    value: &Fp12,
    coefficient: &EllCoeff,
    p: &g1::Point,
    values: &mut [Fp2; FP2_VALUES],
    output: &mut Fp12,
) {
    let [v0, v1, ..] = values;
    Fp2::mul_by_fp_into_in_timing(&coefficient.c1, &p.x, v0);
    Fp2::mul_by_fp_into_in_timing(&coefficient.c2, &p.y, v1);
    Fp12::mul_by_014_into_in_timing(value, &coefficient.c0, v0, v1, output);
}

/// Raises the first value to (p^6 - 1)(p^2 + 1), in place.
fn easy_final_exponent(
    inverse: &mut Fp12,
    work: &mut Work,
    value: &mut Fp12,
) -> Result<(), InverseError> {
    Fp12::inverse_into_in_timing(value, &mut work.fp12, inverse)?;
    value.conjugate_assign_in_timing();
    value.mul_assign_in_timing(inverse, &mut work.fp12);
    frobenius2_into(value, &mut work.fp2_values, inverse);
    value.mul_assign_in_timing(inverse, &mut work.fp12);
    Ok(())
}

/// Raises the first value to (p^12 - 1) / r, in place, using four `Fp12` scratch slots.
fn final_exponent(scratch: &mut PairingScratch) -> Result<(), InverseError> {
    let PairingScratch { values: [v0, v1, v2, v3], work } = scratch;
    easy_final_exponent(v1, work, v0)?;
    exp_by_x(v0, v3, work, v1)?;
    *v2 = *v0;
    v2.conjugate_assign_in_timing();
    v1.mul_assign_in_timing(v2, &mut work.fp12);
    *v2 = *v0;
    cyclotomic_square(&mut work.fp2_values, v2);
    v0.mul_assign_in_timing(v2, &mut work.fp12);
    exp_by_x(v1, v3, work, v2)?;
    v1.conjugate_assign_in_timing();
    v1.mul_assign_in_timing(v2, &mut work.fp12);
    exp_by_x(v1, v3, work, v2)?;
    frobenius1_into(v1, &mut work.fp2_values, v3);
    v2.mul_assign_in_timing(v3, &mut work.fp12);
    exp_by_x(v2, v3, work, v1)?;
    exp_by_x_in_place(v1, v3, work)?;
    frobenius2_into(v2, &mut work.fp2_values, v3);
    v2.conjugate_assign_in_timing();
    v2.mul_assign_in_timing(v1, &mut work.fp12);
    v2.mul_assign_in_timing(v3, &mut work.fp12);
    v0.mul_assign_in_timing(v2, &mut work.fp12);
    Ok(())
}

/// Writes the Frobenius map of `value` into `output`.
fn frobenius1_into(value: &Fp12, values: &mut [Fp2; FP2_VALUES], output: &mut Fp12) {
    let [temporary, ..] = values;
    frobenius6_power1_into(&value.c0, temporary, &mut output.c0);
    frobenius6_power1_into(&value.c1, temporary, &mut output.c1);
    for coordinate in [&mut output.c1.c0, &mut output.c1.c1, &mut output.c1.c2] {
        *temporary = *coordinate;
        Fp2::mul_into_in_timing(temporary, &FROBENIUS_1_COEFFICIENT, coordinate);
    }
}

/// Writes the square of the Frobenius map of `value` into `output`.
fn frobenius2_into(value: &Fp12, values: &mut [Fp2; FP2_VALUES], output: &mut Fp12) {
    let [temporary, ..] = values;
    frobenius6_power2_into(&value.c0, &mut output.c0);
    frobenius6_power2_into(&value.c1, &mut output.c1);
    for coordinate in [&mut output.c1.c0, &mut output.c1.c1, &mut output.c1.c2] {
        *temporary = *coordinate;
        Fp2::mul_by_fp_into_in_timing(temporary, &FROBENIUS_2_COEFFICIENT, coordinate);
    }
}

/// Writes the Frobenius map of an element of Fp6 into `output`.
fn frobenius6_power1_into(value: &Fp6, temporary: &mut Fp2, output: &mut Fp6) {
    Fp2::conjugate_into_in_timing(&value.c0, &mut output.c0);
    Fp2::conjugate_into_in_timing(&value.c1, temporary);
    Fp2::mul_into_in_timing(temporary, &FROBENIUS_6_1_C1, &mut output.c1);
    Fp2::conjugate_into_in_timing(&value.c2, temporary);
    Fp2::mul_by_fp_into_in_timing(temporary, &FROBENIUS_6_1_C2, &mut output.c2);
}

/// Writes the square of the Frobenius map of an element of Fp6 into `output`.
fn frobenius6_power2_into(value: &Fp6, output: &mut Fp6) {
    output.c0 = value.c0;
    Fp2::mul_by_fp_into_in_timing(&value.c1, &FROBENIUS_6_2_C1, &mut output.c1);
    Fp2::mul_by_fp_into_in_timing(&value.c2, &FROBENIUS_6_2_C2, &mut output.c2);
}

/// Returns the square of an element of the cyclotomic subgroup, by the squaring of Granger and
/// Scott.
fn cyclotomic_square(values: &mut [Fp2; FP2_VALUES], value: &mut Fp12) {
    let [v0, v1, v2, v3, v4, v5, v6, v7] = values;
    square_pair(&value.c0.c0, &value.c1.c1, [&mut *v5, &mut *v6, &mut *v7], [&mut *v0, &mut *v1]);
    Fp2::sub_into_in_timing(v0, &value.c0.c0, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::add_into_in_timing(v6, v0, &mut value.c0.c0);
    Fp2::add_into_in_timing(v1, &value.c1.c1, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::add_into_in_timing(v6, v1, &mut value.c1.c1);

    square_pair(&value.c1.c0, &value.c0.c2, [&mut *v5, &mut *v6, &mut *v7], [&mut *v0, &mut *v1]);
    square_pair(&value.c0.c1, &value.c1.c2, [&mut *v5, &mut *v6, v7], [&mut *v2, &mut *v3]);

    Fp2::sub_into_in_timing(v0, &value.c0.c1, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::add_into_in_timing(v6, v0, &mut value.c0.c1);
    Fp2::add_into_in_timing(v1, &value.c1.c2, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::add_into_in_timing(v6, v1, &mut value.c1.c2);
    Fp2::sub_into_in_timing(v2, &value.c0.c2, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::add_into_in_timing(v6, v2, &mut value.c0.c2);
    Fp2::mul_by_nonresidue_into_in_timing(v3, v4);
    Fp2::add_into_in_timing(&value.c1.c0, v4, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::add_into_in_timing(v6, v4, &mut value.c1.c0);
}

/// Copies the four coordinates that a compressed cyclotomic square keeps.
const fn copy_compressed(value: &Fp12, output: &mut Fp12) {
    output.c0.c1 = value.c0.c1;
    output.c0.c2 = value.c0.c2;
    output.c1.c0 = value.c1.c0;
    output.c1.c2 = value.c1.c2;
}

/// Squares, in place, the four coordinates of the compressed form of Karabina of an element of
/// the cyclotomic subgroup; each coordinate is read before it is written.
fn cyclotomic_square_compressed(values: &mut [Fp2; FP2_VALUES], value: &mut Fp12) {
    let [v0, v1, v2, v3, v4, v5, v6, v7, ..] = values;
    Fp2::square_into_in_timing(&value.c0.c1, v0);
    Fp2::square_into_in_timing(&value.c1.c2, v1);
    Fp2::add_into_in_timing(&value.c0.c1, &value.c1.c2, v5);
    Fp2::square_into_in_timing(v5, v2);
    Fp2::add_into_in_timing(v0, v1, v3);
    Fp2::sub_into_in_timing(v2, v3, v5);
    Fp2::add_into_in_timing(&value.c1.c0, &value.c0.c2, v6);
    Fp2::square_into_in_timing(v6, v3);
    Fp2::square_into_in_timing(&value.c1.c0, v2);
    Fp2::mul_by_nonresidue_into_in_timing(v5, v6);
    Fp2::add_into_in_timing(v6, &value.c1.c0, v7);
    Fp2::add_into_in_timing(v7, v7, v5);
    Fp2::add_into_in_timing(v5, v6, &mut value.c1.c0);
    Fp2::mul_by_nonresidue_into_in_timing(v1, v4);
    Fp2::add_into_in_timing(v0, v4, v5);
    Fp2::sub_into_in_timing(v5, &value.c0.c2, v7);
    Fp2::square_into_in_timing(&value.c0.c2, v1);
    Fp2::add_into_in_timing(v7, v7, v6);
    Fp2::add_into_in_timing(v6, v5, &mut value.c0.c2);
    Fp2::mul_by_nonresidue_into_in_timing(v1, v4);
    Fp2::add_into_in_timing(v2, v4, v5);
    Fp2::sub_into_in_timing(v5, &value.c0.c1, v7);
    Fp2::add_into_in_timing(v7, v7, v6);
    Fp2::add_into_in_timing(v6, v5, &mut value.c0.c1);
    Fp2::add_into_in_timing(v2, v1, v0);
    Fp2::sub_into_in_timing(v3, v0, v5);
    Fp2::add_into_in_timing(v5, &value.c1.c2, v7);
    Fp2::add_into_in_timing(v7, v7, v6);
    Fp2::add_into_in_timing(v5, v6, &mut value.c1.c2);
}

/// Writes the numerator and the denominator of c1.c1 of a compressed element, the denominator
/// one when both c1.c0 and c0.c2 are zero.
fn decompression_fraction(
    value: &Fp12,
    temporaries: [&mut Fp2; FRACTION_TEMPORARIES],
    flags: &mut Flags,
    numerator: &mut Fp2,
    denominator: &mut Fp2,
) {
    let [v4, v5, v6, v7] = temporaries;
    Fp2::square_into_in_timing(&value.c0.c1, v4);
    Fp2::sub_into_in_timing(v4, &value.c0.c2, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::add_into_in_timing(v6, v4, v7);
    Fp2::square_into_in_timing(&value.c1.c2, v5);
    Fp2::mul_by_nonresidue_into_in_timing(v5, v6);
    Fp2::add_into_in_timing(v7, v6, v4);
    Fp2::add_into_in_timing(&value.c1.c0, &value.c1.c0, v5);
    Fp2::add_into_in_timing(v5, v5, v6);
    Fp2::mul_into_in_timing(&value.c0.c1, &value.c1.c2, v7);
    Fp2::add_into_in_timing(v7, v7, v5);
    flags.c1_c0_zero = value.c1.c0.zero_flag_in_timing();
    flags.c0_c2_zero = value.c0.c2.zero_flag_in_timing();
    *numerator = *v4;
    numerator.select_assign_in_timing(flags.c1_c0_zero, v5);
    *denominator = *v6;
    denominator.select_assign_in_timing(flags.c1_c0_zero, &value.c0.c2);
    flags.condition = flags.c1_c0_zero & flags.c0_c2_zero;
    *v7 = Fp2::ONE;
    denominator.select_assign_in_timing(flags.condition, v7);
}

/// Completes a compressed element from the numerator of c1.c1 and the inverse of its
/// denominator; an element whose c1.c0 and c0.c2 are zero becomes one.
fn finish_decompression(
    numerator: &Fp2,
    denominator_inverse: &Fp2,
    temporaries: [&mut Fp2; FINISH_TEMPORARIES],
    flags: &mut Flags,
    value: &mut Fp12,
) {
    let [v9, v10, v11, v12] = temporaries;
    Fp2::mul_into_in_timing(numerator, denominator_inverse, &mut value.c1.c1);
    Fp2::mul_into_in_timing(&value.c0.c2, &value.c0.c1, v9);
    Fp2::square_into_in_timing(&value.c1.c1, v10);
    Fp2::sub_into_in_timing(v10, v9, v11);
    Fp2::add_into_in_timing(v11, v11, v10);
    Fp2::sub_into_in_timing(v10, v9, v11);
    Fp2::mul_into_in_timing(&value.c1.c0, &value.c1.c2, v9);
    Fp2::add_into_in_timing(v11, v9, v10);
    Fp2::mul_by_nonresidue_into_in_timing(v10, v11);
    *v12 = Fp2::ONE;
    Fp2::add_into_in_timing(v11, v12, &mut value.c0.c0);
    flags.c1_c0_zero = value.c1.c0.zero_flag_in_timing();
    flags.c0_c2_zero = value.c0.c2.zero_flag_in_timing();
    flags.condition = flags.c1_c0_zero & flags.c0_c2_zero;
    *v9 = Fp2::ZERO;
    value.c0.c0.select_assign_in_timing(flags.condition, v12);
    value.c0.c1.select_assign_in_timing(flags.condition, v9);
    value.c0.c2.select_assign_in_timing(flags.condition, v9);
    value.c1.c0.select_assign_in_timing(flags.condition, v9);
    value.c1.c1.select_assign_in_timing(flags.condition, v9);
    value.c1.c2.select_assign_in_timing(flags.condition, v9);
}

/// Decompresses two compressed elements with one inversion.
fn decompress_two(
    work: &mut Work,
    first: &mut Fp12,
    second: &mut Fp12,
) -> Result<(), InverseError> {
    let Work { fp2_values, homogeneous: _, fp12, flags } = work;
    let [v0, v1, v2, v3, v4, v5, v6, v7] = fp2_values;
    decompression_fraction(first, [&mut *v4, &mut *v5, &mut *v6, &mut *v7], flags, v0, v1);
    decompression_fraction(second, [&mut *v4, &mut *v5, &mut *v6, &mut *v7], flags, v2, v3);
    Fp2::mul_into_in_timing(v1, v3, v4);
    Fp2::inverse_into_in_timing(v4, fp12.fp2(), v5)?;
    Fp2::mul_into_in_timing(v5, v3, v4);
    Fp2::mul_into_in_timing(v5, v1, v3);
    finish_decompression(v0, v4, [&mut *v1, &mut *v5, &mut *v6, &mut *v7], flags, first);
    finish_decompression(v2, v3, [v0, v1, v4, v5], flags, second);
    Ok(())
}

/// Returns the two coordinates of the square of the element `a + b s` of Fp4, which is
/// `Fp2[s] / (s^2 - (u + 1))`.
// reason: compiles 1 copy of squaring as a barrier for unknown operands.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "a and b are the Fp2 coordinates of a + b s")]
fn square_pair(a: &Fp2, b: &Fp2, temporaries: [&mut Fp2; PAIR_TEMPORARIES], output: [&mut Fp2; 2]) {
    let [first, second] = output;
    let [product, sum, shifted] = temporaries;
    Fp2::mul_into_in_timing(a, b, product);
    Fp2::add_into_in_timing(a, b, sum);
    Fp2::mul_by_nonresidue_into_in_timing(b, shifted);
    Fp2::add_into_in_timing(shifted, a, second);
    Fp2::mul_into_in_timing(sum, second, shifted);
    Fp2::sub_into_in_timing(shifted, product, sum);
    Fp2::mul_by_nonresidue_into_in_timing(product, shifted);
    Fp2::sub_into_in_timing(sum, shifted, first);
    Fp2::add_into_in_timing(product, product, second);
}

/// Writes `value^x` into `output` for the curve parameter x, an element of the cyclotomic
/// subgroup, using `second` as the scratch of its compressed squares.
fn exp_by_x(
    value: &Fp12,
    second: &mut Fp12,
    work: &mut Work,
    output: &mut Fp12,
) -> Result<(), InverseError> {
    copy_compressed(value, output);
    exp_by_x_in_place(output, second, work)
}

/// Replaces `value` by `value^x` for the curve parameter x, an element of the cyclotomic
/// subgroup, using `second` as the scratch of its compressed squares.
fn exp_by_x_in_place(
    value: &mut Fp12,
    second: &mut Fp12,
    work: &mut Work,
) -> Result<(), InverseError> {
    for _ in 0..FIRST_SQUARINGS {
        cyclotomic_square_compressed(&mut work.fp2_values, value);
    }
    copy_compressed(value, second);
    for _ in 0..SECOND_SQUARINGS {
        cyclotomic_square_compressed(&mut work.fp2_values, second);
    }
    decompress_two(work, value, second)?;
    value.mul_assign_in_timing(second, &mut work.fp12);
    for squarings in DENSE_SQUARINGS {
        for _ in 0..squarings {
            cyclotomic_square(&mut work.fp2_values, second);
        }
        value.mul_assign_in_timing(second, &mut work.fp12);
    }
    cyclotomic_square(&mut work.fp2_values, value);
    value.conjugate_assign_in_timing();
    Ok(())
}

/// Returns 1 when either point is the point at infinity and 0 otherwise.
// reason: acts as a barrier so both flags are read as unknown operands.
#[inline(never)]
#[expect(
    clippy::min_ident_chars,
    reason = "p and q are the points of a pairing, as arkworks names them"
)]
fn combine_infinity(p: &g1::Point, q: &g2::Point) -> u64 {
    u64::from(bittensor_timing::opaque(u8::from(p.infinity)))
        | u64::from(bittensor_timing::opaque(u8::from(q.infinity)))
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use alloc::vec::Vec;

    use vectors::foreign;
    use vectors::table::{Row, Table};

    use super::*;
    use crate::bls12_381::field::montgomery;
    use crate::bls12_381::field::montgomery::tests::Big;
    use crate::bls12_381::jacobian::{Arithmetic as _, PublicField as _};

    /// The row of `table` whose id is `id`.
    fn row(table: Table, id: &str) -> Row {
        table.rows().find(|row| row.get("id").unwrap().as_str() == id).expect("the row exists")
    }

    /// The fixed-length bytes of the hex cell `field_name` of `row`.
    fn array<const N: usize>(row: &Row, field_name: &str) -> [u8; N] {
        row.get(field_name).unwrap().parse_bytes().unwrap()
    }

    /// The arkworks encoding of `value`.
    fn ark(value: &Fp12) -> [u8; fp12::ARK_BYTES] {
        let mut scratch = fp12::SecretScratch::ZERO;
        let mut encoded = [0; fp12::ARK_BYTES];
        value.encode_ark(&mut scratch, &mut encoded);
        encoded
    }

    /// The element of Fp of the little-endian `encoded`.
    fn fp_le(encoded: &[u8; field::FP_BYTES]) -> Fp {
        let mut big_endian = *encoded;
        big_endian.reverse();
        Fp::decode(&big_endian).unwrap()
    }

    /// The element of Fp12 of the arkworks encoding in the cell `field_name` of the pairing row.
    fn fp12_row(field_name: &str) -> Fp12 {
        let encoded =
            array::<{ fp12::ARK_BYTES }>(&row(foreign::BLS12_381_PAIRING, "generator"), field_name);
        let (coordinates, _) = encoded.as_chunks::<{ field::FP_BYTES }>();
        let (pairs, _) = coordinates.as_chunks::<2>();
        let elements: Vec<Fp2> =
            pairs.iter().map(|[c0, c1]| Fp2 { c0: fp_le(c0), c1: fp_le(c1) }).collect();
        let [a0, a1, a2, b0, b1, b2] = <[Fp2; 6]>::try_from(elements).unwrap();
        Fp12 { c0: Fp6 { c0: a0, c1: a1, c2: a2 }, c1: Fp6 { c0: b0, c1: b1, c2: b2 } }
    }

    /// The modulus p.
    fn modulus() -> Big {
        montgomery::tests::big(montgomery::FP_MODULUS.limbs())
    }

    /// The nonresidue u + 1 raised to (p - 1) / `divisor`.
    fn nonresidue_power(divisor: u64) -> Fp2 {
        let (exponent, remainder) = montgomery::tests::div_small(
            &montgomery::tests::sub_big(&modulus(), &montgomery::tests::big(&[1])),
            divisor,
        );
        assert_eq!(remainder, 0);
        montgomery::tests::pow(&Fp2 { c0: Fp::ONE, c1: Fp::ONE }, &exponent)
    }

    /// Returns `value^p` in Fp12, by squaring and multiplying from the top bit of p.
    fn pow_p(value: &Fp12) -> Fp12 {
        let mut scratch = fp12::SecretScratch::ZERO;
        let mut power = Fp12::ONE;
        let mut square = Fp12::ZERO;
        let exponent = modulus();
        for index in (0..montgomery::tests::BIG_BITS).rev() {
            Fp12::square_into(&power, &mut scratch, &mut square);
            power = square;
            if montgomery::tests::bit(&exponent, index) == 1 {
                power.mul_assign(value, &mut scratch);
            }
        }
        power
    }

    /// Returns the Frobenius map of `value`.
    fn frobenius1(value: &Fp12) -> Fp12 {
        let mut output = Fp12::ZERO;
        let mut values = [Fp2::ZERO; FP2_VALUES];
        frobenius1_into(value, &mut values, &mut output);
        output
    }

    /// Returns the square of the Frobenius map of `value`.
    fn frobenius2(value: &Fp12) -> Fp12 {
        let mut output = Fp12::ZERO;
        let mut values = [Fp2::ZERO; FP2_VALUES];
        frobenius2_into(value, &mut values, &mut output);
        output
    }

    /// The decoded compressed generator of G1 and of G2 of the point rows.
    fn generators() -> (g1::Point, g2::Point) {
        let g1_row = row(foreign::BLS12_381_G1_POINTS, "generator_rfc_sgn0_ark_sort_disagreement");
        let g2_row = row(
            foreign::BLS12_381_G2_POINTS,
            "generator_rfc_first_nonzero_sgn0_ark_sort_disagreement",
        );
        let g1_point = *g1::decode_compressed(&array::<48>(&g1_row, "compressed")).unwrap().point();
        let compressed = array::<{ g2::COMPRESSED_BYTES }>(&g2_row, "compressed");
        (g1_point, *g2::decode_compressed(&compressed).unwrap().point())
    }

    #[test]
    fn the_miller_loop_of_the_generators_is_the_miller_row() {
        let (g1_point, g2_point) = generators();
        let mut scratch = SecretScratch::ZERO;
        fused_miller(&g1_point, &g2_point, &mut scratch.coefficient, &mut scratch.work);
        assert_eq!(ark(scratch.value()), ark(&fp12_row("miller_ark")));
    }

    #[test]
    fn the_easy_part_of_the_final_exponent_of_the_miller_row_is_the_easy_row() {
        let mut scratch = SecretScratch::ZERO;
        let PairingScratch { values: [first, inverse, ..], work } = &mut scratch.work;
        *first = fp12_row("miller_ark");
        easy_final_exponent(inverse, work, first).unwrap();
        assert_eq!(ark(scratch.value()), ark(&fp12_row("easy_final_ark")));
    }

    #[test]
    fn the_final_exponent_of_the_miller_row_is_the_final_row() {
        let mut scratch = SecretScratch::ZERO;
        scratch.work.values[0] = fp12_row("miller_ark");
        final_exponent(&mut scratch.work).unwrap();
        assert_eq!(ark(scratch.value()), ark(&fp12_row("final_ark")));
    }

    #[test]
    fn the_frobenius_map_raises_to_the_power_p() {
        let value = fp12_row("miller_ark");
        assert!(frobenius1(&value).eql(&pow_p(&value)));
    }

    #[test]
    fn the_square_of_the_frobenius_map_raises_to_the_power_p_squared() {
        let value = fp12_row("miller_ark");
        assert!(frobenius2(&value).eql(&pow_p(&pow_p(&value))));
    }

    #[test]
    fn the_frobenius_maps_of_fp6_raise_to_the_powers_p_and_p_squared() {
        let value = fp12_row("miller_ark");
        let embedded = Fp12 { c0: value.c0, c1: Fp6::ZERO };
        let first = pow_p(&embedded);
        let mut power1 = Fp6::ZERO;
        let mut temporary = Fp2::ZERO;
        frobenius6_power1_into(&value.c0, &mut temporary, &mut power1);
        let mut power2 = Fp6::ZERO;
        frobenius6_power2_into(&value.c0, &mut power2);
        assert!(power1.eql(&first.c0));
        assert!(power2.eql(&pow_p(&first).c0));
    }

    #[test]
    fn the_frobenius_coefficients_are_powers_of_the_nonresidue() {
        let sixth = nonresidue_power(6);
        let third = nonresidue_power(3);
        assert!(FROBENIUS_1_COEFFICIENT.eql(&sixth));
        let sixth_squared_frobenius = sixth.conjugate().mul(&sixth);
        assert!(sixth_squared_frobenius.eql(&Fp2 { c0: FROBENIUS_2_COEFFICIENT, c1: Fp::ZERO }));
        assert!(FROBENIUS_6_1_C1.eql(&third));
        assert!(third.square().eql(&Fp2 { c0: FROBENIUS_6_1_C2, c1: Fp::ZERO }));
        let third_squared_frobenius = third.conjugate().mul(&third);
        assert!(third_squared_frobenius.eql(&Fp2 { c0: FROBENIUS_6_2_C1, c1: Fp::ZERO }));
        let fourth_power = third_squared_frobenius.square();
        assert!(fourth_power.eql(&Fp2 { c0: FROBENIUS_6_2_C2, c1: Fp::ZERO }));
    }

    #[test]
    fn secret_scratch_debug_output_is_redacted() {
        assert_eq!(format!("{:?}", SecretScratch::ZERO), "SecretScratch(<redacted>)");
    }
}
