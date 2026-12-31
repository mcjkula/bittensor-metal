//! Arithmetic modulo `q = 8_380_417` for FIPS 204 ML-DSA-65: Montgomery reduction, Barrett-style
//! reductions, high/low bit decomposition, hints, and the 256 NTT twiddle factors.
//!
//! Coefficients are stored as signed `i32`. Centered Montgomery twiddles keep every product well
//! inside the `(-2^31 * q, 2^31 * q)` domain of [`montgomery_reduce`], and lazy forward NTT
//! bounds stay far below `i32::MAX`, so wrapping operations never wrap and carry no overflow
//! checks.

/// The ML-DSA modulus `q = 2^23 - 2^13 + 1`.
pub(crate) const MODULUS: i32 = 8_380_417;

/// The modulus `q` widened to `i64` for Montgomery products.
const Q_WIDE: i64 = 8_380_417;

/// `(q - 1) / 2`, the upper bound of centered residues modulo `q`.
pub(crate) const HALF_Q: i32 = (MODULUS - 1) / 2;

/// Coefficients per polynomial in `R_q = Z_q[X] / (X^256 + 1)`.
pub(crate) const N: usize = 256;

/// Matrix row dimension `k` of ML-DSA-65.
pub(crate) const K: usize = 6;

/// Matrix column dimension `l` of ML-DSA-65.
pub(crate) const RANK_L: usize = 5;

/// Dropped bits `d` of `Power2Round`.
pub(crate) const DROPPED_BITS: u32 = 13;

/// Rounding offset `2^(d - 1) - 1 = 4095` for `Power2Round`.
const POWER2ROUND_OFFSET: i32 = 4_095;

/// Secret coefficient bound `eta` of ML-DSA-65.
pub(crate) const ETA: i32 = 4;

/// Challenge Hamming weight `tau` of ML-DSA-65.
pub(crate) const TAU: usize = 49;

/// Rejection bound offset `beta = tau * eta = 196` of ML-DSA-65.
pub(crate) const BETA: i32 = 196;

/// Masking range `gamma1 = 2^19` of ML-DSA-65.
pub(crate) const GAMMA1: i32 = 1 << 19;

/// Low-order rounding range `gamma2 = (q - 1) / 32 = 261_888` of ML-DSA-65.
pub(crate) const GAMMA2: i32 = (MODULUS - 1) / 32;

/// `2 * gamma2 = 523_776`.
const TWO_GAMMA2: i32 = 2 * GAMMA2;

/// Maximum hint weight `omega` of ML-DSA-65.
pub(crate) const OMEGA: usize = 55;

/// Bytes of the commitment hash `c_tilde` (`lambda / 4 = 192 / 4 = 48`).
pub(crate) const C_TILDE_BYTES: usize = 48;

/// Bytes of one 10-bit packed `t1` polynomial.
pub(crate) const T1_POLY_BYTES: usize = 320;

/// Bytes of one 13-bit packed `t0` polynomial.
pub(crate) const T0_POLY_BYTES: usize = 416;

/// Bytes of one 4-bit packed `s1` or `s2` polynomial (`eta = 4`).
pub(crate) const ETA_POLY_BYTES: usize = 128;

/// Bytes of one 20-bit packed `z` or `y` polynomial (`gamma1 = 2^19`).
pub(crate) const Z_POLY_BYTES: usize = 640;

/// Bytes of one 4-bit packed `w1` polynomial.
pub(crate) const W1_POLY_BYTES: usize = 128;

/// Bytes of the packed hint vector `h` (`omega + k = 61`).
pub(crate) const HINT_BYTES: usize = OMEGA + K;

/// `q^-1 mod 2^32 = 58_728_449` for 32-bit signed Montgomery reduction.
const Q_INV: i32 = 58_728_449;

/// Bit width of the Montgomery radix `R = 2^32`.
const MONTGOMERY_SHIFT: u32 = 32;

/// `R^2 mod q = 2_365_951`.
const R_SQUARED_MOD_Q: i64 = 2_365_951;

/// `256^-1 mod q = 8_347_681`.
const INV_N: i64 = 8_347_681;

/// `(256^-1 * R^2) mod q = 41_978`.
///
/// Fused into the final inverse NTT layer so every inverse transform cancels both its own
/// Montgomery reduction factor `R^-1` and the `R^-1` introduced by pointwise Montgomery
/// multiplication, eliminating any `to_mont` conversion pass.
pub(crate) const F_MONT_R: i32 = 41_978;

/// Final inverse-NTT outer twiddle `ZETAS[1]` fused with [`F_MONT_R`]:
/// `montgomery_multiply(F_MONT_R, ZETAS[1]) = 256^-1 * zeta^128 * R^2 mod q`.
pub(crate) const FINAL_INVERSE_ZETA: i32 = montgomery_multiply_const(F_MONT_R, ZETAS[1]);

/// Rounding offset `2^22` for [`reduce32`].
const REDUCE32_ROUND: i32 = 1 << 22;

/// Shift width of [`reduce32`].
const REDUCE32_SHIFT: u32 = 23;

/// Shift extracting the sign bit of an `i32` as a bitmask (`0` or `-1`).
pub(crate) const SIGN_SHIFT: u32 = 31;

/// Low-bit rounding offset for ML-DSA-65 [`decompose`].
const DECOMPOSE_ROUND_LOW: i32 = 127;

/// First shift of ML-DSA-65 [`decompose`].
const DECOMPOSE_SHIFT_LOW: u32 = 7;

/// Barrett-style reciprocal multiplier for `gamma2 = (q - 1) / 32`.
const DECOMPOSE_MULTIPLIER: i32 = 1_025;

/// Second rounding offset for ML-DSA-65 [`decompose`].
const DECOMPOSE_ROUND_HIGH: i32 = 1 << 21;

/// Second shift of ML-DSA-65 [`decompose`].
const DECOMPOSE_SHIFT_HIGH: u32 = 22;

/// Mask modulo `m = (q - 1) / (2 * gamma2) = 16`.
const HIGH_BITS_MASK: i32 = 15;

const _: () = assert!(MODULUS.wrapping_mul(Q_INV) == 1, "q times q^-1 is 1 modulo 2^32");

const _: () = assert!(
    R_SQUARED_MOD_Q
        == (((1_i64 << MONTGOMERY_SHIFT) % Q_WIDE) * ((1_i64 << MONTGOMERY_SHIFT) % Q_WIDE))
            % Q_WIDE,
    "R_SQUARED_MOD_Q is 2^64 mod q"
);

const _: () = assert!((INV_N * 256) % Q_WIDE == 1, "INV_N is 256^-1 mod q");

const _: () = assert!(
    matches!((widen_i32_const(F_MONT_R) * 256).checked_rem_euclid(Q_WIDE), Some(R_SQUARED_MOD_Q)),
    "F_MONT_R times 256 is R^2 modulo q"
);

/// The 256 powers of `zeta = 1753` in centered Montgomery form `(-q/2, q/2)`, indexed by the
/// 8-bit reversal of the exponent: `ZETAS[m] = centered(zeta^bitrev8(m) * R mod q)`.
#[rustfmt::skip]
pub(crate) static ZETAS: [i32; N] = [
    -4_186_625, 25_847, -2_608_894, -518_909, 237_124, -777_960, -876_248, 466_468,
    1_826_347, 2_353_451, -359_251, -2_091_905, 3_119_733, -2_884_855, 3_111_497, 2_680_103,
    2_725_464, 1_024_112, -1_079_900, 3_585_928, -549_488, -1_119_584, 2_619_752, -2_108_549,
    -2_118_186, -3_859_737, -1_399_561, -3_277_672, 1_757_237, -19_422, 4_010_497, 280_005,
    2_706_023, 95_776, 3_077_325, 3_530_437, -1_661_693, -3_592_148, -2_537_516, 3_915_439,
    -3_861_115, -3_043_716, 3_574_422, -2_867_647, 3_539_968, -300_467, 2_348_700, -539_299,
    -1_699_267, -1_643_818, 3_505_694, -3_821_735, 3_507_263, -2_140_649, -1_600_420, 3_699_596,
    811_944, 531_354, 954_230, 3_881_043, 3_900_724, -2_556_880, 2_071_892, -2_797_779,
    -3_930_395, -1_528_703, -3_677_745, -3_041_255, -1_452_451, 3_475_950, 2_176_455, -1_585_221,
    -1_257_611, 1_939_314, -4_083_598, -1_000_202, -3_190_144, -3_157_330, -3_632_928, 126_922,
    3_412_210, -983_419, 2_147_896, 2_715_295, -2_967_645, -3_693_493, -411_027, -2_477_047,
    -671_102, -1_228_525, -22_981, -1_308_169, -381_987, 1_349_076, 1_852_771, -1_430_430,
    -3_343_383, 264_944, 508_951, 3_097_992, 44_288, -1_100_098, 904_516, 3_958_618,
    -3_724_342, -8_578, 1_653_064, -3_249_728, 2_389_356, -210_977, 759_969, -1_316_856,
    189_548, -3_553_272, 3_159_746, -1_851_402, -2_409_325, -177_440, 1_315_589, 1_341_330,
    1_285_669, -1_584_928, -812_732, -1_439_742, -3_019_102, -3_881_060, -3_628_969, 3_839_961,
    2_091_667, 3_407_706, 2_316_500, 3_817_976, -3_342_478, 2_244_091, -2_446_433, -3_562_462,
    266_997, 2_434_439, -1_235_728, 3_513_181, -3_520_352, -3_759_364, -1_197_226, -3_193_378,
    900_702, 1_859_098, 909_542, 819_034, 495_491, -1_613_174, -43_260, -522_500,
    -655_327, -3_122_442, 2_031_748, 3_207_046, -3_556_995, -525_098, -768_622, -3_595_838,
    342_297, 286_988, -2_437_823, 4_108_315, 3_437_287, -3_342_277, 1_735_879, 203_044,
    2_842_341, 2_691_481, -2_590_150, 1_265_009, 4_055_324, 1_247_620, 2_486_353, 1_595_974,
    -3_767_016, 1_250_494, 2_635_921, -3_548_272, -2_994_039, 1_869_119, 1_903_435, -1_050_970,
    -1_333_058, 1_237_275, -3_318_210, -1_430_225, -451_100, 1_312_455, 3_306_115, -1_962_642,
    -1_279_661, 1_917_081, -2_546_312, -1_374_803, 1_500_165, 777_191, 2_235_880, 3_406_031,
    -542_412, -2_831_860, -1_671_176, -1_846_953, -2_584_293, -3_724_270, 594_136, -3_776_993,
    -2_013_608, 2_432_395, 2_454_455, -164_721, 1_957_272, 3_369_112, 185_531, -1_207_385,
    -3_183_426, 162_844, 1_616_392, 3_014_001, 810_149, 1_652_634, -3_694_233, -1_799_107,
    -3_038_916, 3_523_897, 3_866_901, 269_760, 2_213_111, -975_884, 1_717_735, 472_078,
    -426_683, 1_723_600, -1_803_090, 1_910_376, -1_667_432, -1_104_333, -260_646, -3_833_893,
    -2_939_036, -2_235_985, -420_899, -2_286_327, 183_443, -976_891, 1_612_842, -3_545_687,
    -554_416, 3_919_660, -48_306, -1_362_209, 3_937_738, 1_400_424, -846_154, 1_976_782,
];

/// Low 32 bits of `value`, preserving two's complement representation.
const fn truncate_i64_to_i32(value: i64) -> i32 {
    crate::cast::truncate_u64_to_u32(value.cast_unsigned()).cast_signed()
}

/// Widens an `i32` to `i64` in `const` contexts without branches.
const fn widen_i32_const(value: i32) -> i64 {
    let [b0, b1, b2, b3] = value.to_le_bytes();
    let [fill, ..] = (value >> SIGN_SHIFT).to_le_bytes();
    i64::from_le_bytes([b0, b1, b2, b3, fill, fill, fill, fill])
}

/// Compile-time Montgomery product `left * right * R^-1 mod q` for `const` twiddle initializers.
const fn montgomery_multiply_const(left: i32, right: i32) -> i32 {
    let product = widen_i32_const(left).wrapping_mul(widen_i32_const(right));
    let multiple = truncate_i64_to_i32(product).wrapping_mul(Q_INV);
    let reduced =
        product.wrapping_sub(widen_i32_const(multiple).wrapping_mul(Q_WIDE)) >> MONTGOMERY_SHIFT;
    truncate_i64_to_i32(reduced)
}

/// Returns `value * R^-1 mod q` in `(-q, q)` for `value` in `(-2^31 * q, 2^31 * q)`.
pub(crate) fn montgomery_reduce(value: i64) -> i32 {
    let multiple = truncate_i64_to_i32(value).wrapping_mul(Q_INV);
    // reason: `|value| < 2^31 * q` and `|multiple * q| <= 2^31 * q`, so the difference is an exact
    // multiple of `2^32` whose magnitude stays below `2^32 * q`, fitting in `i64`.
    let reduced = value.wrapping_sub(i64::from(multiple).wrapping_mul(Q_WIDE)) >> MONTGOMERY_SHIFT;
    truncate_i64_to_i32(reduced)
}

/// Returns `left * right * R^-1 mod q` in `(-q, q)`.
pub(crate) fn montgomery_multiply(left: i32, right: i32) -> i32 {
    // reason: callers pass operands whose product magnitude stays below `2^31 * q`.
    montgomery_reduce(i64::from(left).wrapping_mul(i64::from(right)))
}

/// Partially reduces `value` modulo `q` into `(-q, q)` for `|value| <= 2^31 - 2^22 - 1`.
pub(crate) const fn reduce32(value: i32) -> i32 {
    // reason: `value` is within `[-2^31 + 2^22, 2^31 - 2^22 - 1]`, so adding `2^22` never wraps
    // and subtracting `quotient * q` leaves a value strictly in `(-q, q)`.
    let quotient = value.wrapping_add(REDUCE32_ROUND) >> REDUCE32_SHIFT;
    value.wrapping_sub(quotient.wrapping_mul(MODULUS))
}

/// Reduces `value` modulo `q` into the canonical range `[0, q)` without branches.
pub(crate) const fn freeze(value: i32) -> i32 {
    let reduced = reduce32(value);
    // reason: `reduced` is in `(-q, q)`, so adding `q` iff negative lands in `[0, q)`.
    reduced.wrapping_add((reduced >> SIGN_SHIFT) & MODULUS)
}

/// Reduces `value` modulo `q` into the centered range `[-(q - 1)/2, (q - 1)/2]` without branches.
pub(crate) const fn center_mod(value: i32) -> i32 {
    let canonical = freeze(value);
    // reason: `canonical` is in `[0, q)`, so `HALF_Q - canonical < 0` iff `canonical > (q - 1)/2`.
    let excess = HALF_Q.wrapping_sub(canonical) >> SIGN_SHIFT;
    canonical.wrapping_sub(excess & MODULUS)
}

/// FIPS 204 Algorithm 35 (`Power2Round`): decomposes `r` in `[0, q)` into `(r1, r0)` with
/// `r == r1 * 2^13 + r0`, `r1` in `[0, 1023]`, and `r0` in `[-4095, 4096]`.
pub(crate) const fn power2round(value: i32) -> (i32, i32) {
    // reason: `value` is in `[0, q)`, so adding `4095` fits `i32` and `r1 <= 1023`.
    let high = value.wrapping_add(POWER2ROUND_OFFSET) >> DROPPED_BITS;
    let low = value.wrapping_sub(high << DROPPED_BITS);
    (high, low)
}

/// FIPS 204 Algorithm 36 (`Decompose`) for ML-DSA-65 (`gamma2 = (q - 1) / 32`): division-free,
/// constant-time decomposition of `value` into `(r1, r0)` with `r1` in `[0, 15]` and
/// `r0` in `[-gamma2, gamma2]` satisfying `value == r1 * 2 * gamma2 + r0 (mod q)`.
pub(crate) const fn decompose(value: i32) -> (i32, i32) {
    let canonical = freeze(value);
    // reason: `canonical <= 8_380_416`, so `low <= 65_472` and `low * 1025 + 2^21 <= 69_205_952`.
    let low_shifted = canonical.wrapping_add(DECOMPOSE_ROUND_LOW) >> DECOMPOSE_SHIFT_LOW;
    let high_raw =
        low_shifted.wrapping_mul(DECOMPOSE_MULTIPLIER).wrapping_add(DECOMPOSE_ROUND_HIGH)
            >> DECOMPOSE_SHIFT_HIGH;
    let high = high_raw & HIGH_BITS_MASK;
    let remainder = canonical.wrapping_sub(high.wrapping_mul(TWO_GAMMA2));
    // reason: when `high_raw == 16` wrapped to `0`, `remainder >= 8_118_529 > HALF_Q`, so the sign
    // mask subtracts `q`, placing `low` in `[-gamma2, -1]`.
    let low = remainder.wrapping_sub(((HALF_Q.wrapping_sub(remainder)) >> SIGN_SHIFT) & MODULUS);
    (high, low)
}

/// FIPS 204 Algorithm 37 (`HighBits`) for ML-DSA-65.
pub(crate) const fn high_bits(value: i32) -> i32 {
    let (high, _) = decompose(value);
    high
}

/// FIPS 204 Algorithm 38 (`LowBits`) for ML-DSA-65.
pub(crate) const fn low_bits(value: i32) -> i32 {
    let (_, low) = decompose(value);
    low
}

/// Returns `0` iff `|centered| < bound` and `u32::MAX` otherwise, for `centered` in
/// `[-(q - 1)/2, (q - 1)/2]` and positive `bound`.
pub(crate) const fn centered_exceeds_norm_mask(centered: i32, bound: i32) -> u32 {
    // reason: callers pass positive norm bounds (`GAMMA1 - BETA`, `GAMMA2`, `GAMMA2 - BETA`).
    let limit = bound.wrapping_sub(1);
    let sign = centered >> SIGN_SHIFT;
    // reason: `centered` is in `[-(q - 1)/2, (q - 1)/2]`, so `abs` fits in `i32`.
    let magnitude = (centered ^ sign).wrapping_sub(sign);
    (limit.wrapping_sub(magnitude) >> SIGN_SHIFT).cast_unsigned()
}

/// Returns `1` iff `HighBits(left) != HighBits(right)`, without branches.
pub(crate) const fn high_bits_differ(left: i32, right: i32) -> u8 {
    let diff = high_bits(left) ^ high_bits(right);
    let nonzero = (diff | diff.wrapping_neg()).cast_unsigned() >> SIGN_SHIFT;
    let [bit, ..] = nonzero.to_le_bytes();
    bit
}

/// FIPS 204 Algorithm 40 (`UseHint`) for ML-DSA-65 (`m = 16`): adjusts `HighBits(value)` using
/// public `hint` (`0` or `1`).
pub(crate) const fn use_hint(hint: u8, value: i32) -> i32 {
    let (high, low) = decompose(value);
    if hint == 0 {
        return high;
    }
    if low > 0 {
        high.wrapping_add(1) & HIGH_BITS_MASK
    } else {
        high.wrapping_sub(1) & HIGH_BITS_MASK
    }
}
