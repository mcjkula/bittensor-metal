//! The fixed addition chain of the exponent (p - 3) / 4 of Fp, which the
//! secret inverse and the square root of RFC 9380 share.

use crate::bls12_381::field::{self, Fp};
use crate::bls12_381::jacobian::TimingArithmetic as _;

/// 2 squarings in a row of the chain.
const SQUARINGS2: u32 = 2;

/// 3 squarings in a row of the chain.
const SQUARINGS3: u32 = 3;

/// 4 squarings in a row of the chain.
const SQUARINGS4: u32 = 4;

/// 5 squarings in a row of the chain.
const SQUARINGS5: u32 = 5;

/// 6 squarings in a row of the chain.
const SQUARINGS6: u32 = 6;

/// 7 squarings in a row of the chain.
const SQUARINGS7: u32 = 7;

/// 8 squarings in a row of the chain.
const SQUARINGS8: u32 = 8;

/// 9 squarings in a row of the chain.
const SQUARINGS9: u32 = 9;

/// 12 squarings in a row of the chain.
const SQUARINGS12: u32 = 12;

/// Returns `value^((p - 3) / 4)`, with the sixteen elements of `chain` as its scratch.
#[expect(
    clippy::too_many_lines,
    reason = "one straight-line addition chain of 150 steps; split, its steps would lose the \
              shared names of the powers they reuse"
)]
pub(crate) fn pm3_div4(value: &Fp, chain: [&mut Fp; field::CHAIN_LEN]) -> Fp {
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = chain;
    *v0 = *value;
    *v1 = v0.square_in_timing();
    *v9 = v1.mul_in_timing(v0);
    *v5 = v1.square_in_timing();
    *v2 = v9.mul_in_timing(v1);
    *v7 = v5.mul_in_timing(v9);
    *v10 = v2.mul_in_timing(v5);
    *v13 = v7.mul_in_timing(v5);
    *v4 = v10.mul_in_timing(v5);
    *v8 = v13.mul_in_timing(v5);
    *v15 = v4.mul_in_timing(v5);
    *v11 = v8.mul_in_timing(v5);
    *v3 = v15.mul_in_timing(v5);
    *v12 = v11.mul_in_timing(v5);
    *v1 = v4.square_in_timing();
    *v14 = v12.mul_in_timing(v5);
    *v6 = v1.mul_in_timing(v9);
    *v5 = v1.mul_in_timing(v2);
    square_times(SQUARINGS12, v1);
    *v1 = v1.mul_in_timing(v15);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v8);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v2);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v7);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v12);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS2, v1);
    *v1 = v1.mul_in_timing(v9);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v10);
    square_times(SQUARINGS3, v1);
    *v1 = v1.mul_in_timing(v9);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v8);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v14);
    square_times(SQUARINGS3, v1);
    *v1 = v1.mul_in_timing(v0);
    square_times(SQUARINGS8, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v12);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v13);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v6);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v10);
    square_times(SQUARINGS8, v1);
    *v1 = v1.mul_in_timing(v6);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v12);
    square_times(SQUARINGS9, v1);
    *v1 = v1.mul_in_timing(v11);
    square_times(SQUARINGS2, v1);
    *v1 = v1.mul_in_timing(v9);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v7);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v2);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v10);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v12);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v6);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v11);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v11);
    square_times(SQUARINGS8, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v3);
    square_times(SQUARINGS9, v1);
    *v1 = v1.mul_in_timing(v8);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS3, v1);
    *v1 = v1.mul_in_timing(v9);
    square_times(SQUARINGS8, v1);
    *v1 = v1.mul_in_timing(v8);
    square_times(SQUARINGS3, v1);
    *v1 = v1.mul_in_timing(v9);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v10);
    square_times(SQUARINGS9, v1);
    *v1 = v1.mul_in_timing(v8);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v3);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS3, v1);
    *v1 = v1.mul_in_timing(v9);
    square_times(SQUARINGS8, v1);
    *v1 = v1.mul_in_timing(v3);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v8);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v7);
    square_times(SQUARINGS7, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v6);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS5, v1);
    *v1 = v1.mul_in_timing(v5);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v4);
    square_times(SQUARINGS6, v1);
    *v1 = v1.mul_in_timing(v3);
    square_times(SQUARINGS4, v1);
    *v1 = v1.mul_in_timing(v2);
    v1.square_in_timing()
}

/// Squares `value` in place `count` times, for a caller holding the timing mode.
// reason: kept out of line so that each run of squarings is 1 call.
#[inline(never)]
fn square_times(count: u32, value: &mut Fp) {
    for _ in 0..count {
        *value = value.square_in_timing();
    }
}
