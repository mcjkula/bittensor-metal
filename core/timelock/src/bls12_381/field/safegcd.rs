//! Constant-time 381-bit Bernstein-Yang `safegcd` inversion for BLS12-381 `Fp`:
//! `divsteps62` on 64-bit targets (18 batches = 1,116 steps) and `divsteps30` on 32-bit targets
//! (37 batches = 1,110 steps), both exceeding the Bernstein-Yang worst-case bound
//! `floor((49 * 381 + 57) / 17) = 1,102`.

use crate::bls12_381::field;

mod narrow;
mod wide;

/// Target-specific Bernstein-Yang `safegcd` inversion backend.
trait Inverter {
    /// Returns the Montgomery-form inverse of nonzero `value` in constant time.
    fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS];
}

/// 64-bit `divsteps62` inverter backend.
struct WideInverter;

/// 32-bit `divsteps30` inverter backend.
struct NarrowInverter;

impl Inverter for WideInverter {
    // laws: unverified -- runs 64-bit Bernstein-Yang divsteps62 multi-limb inversion loop
    fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
        wide::invert_fp(value)
    }
}

impl Inverter for NarrowInverter {
    // laws: unverified -- runs 32-bit Bernstein-Yang divsteps30 multi-limb inversion loop
    fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
        narrow::invert_fp(value)
    }
}

const _: (WideInverter, NarrowInverter) = (WideInverter, NarrowInverter);

/// Returns the Montgomery-form inverse of nonzero `value` in constant time.
#[cfg(target_pointer_width = "64")]
// reason: kept out of line so `safegcd` compiles 1 copy for both public and secret callers.
#[inline(never)]
pub(crate) fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    WideInverter::invert_fp(value)
}

/// Returns the Montgomery-form inverse of nonzero `value` in constant time.
#[cfg(not(target_pointer_width = "64"))]
// reason: kept out of line so `safegcd` compiles 1 copy for both public and secret callers.
#[inline(never)]
pub(crate) fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    NarrowInverter::invert_fp(value)
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;
    use crate::bls12_381::field::{Fp, montgomery};
    use crate::bls12_381::jacobian::{Arithmetic as _, PublicField as _};

    #[test]
    fn narrow_divsteps30_matches_wide_and_inverts_to_one() {
        let mut rng = SplitMix64::new(0x5341_4645_4743_4433);
        let samples = [
            *Fp::ONE.montgomery_limbs(),
            *Fp::ONE.add(&Fp::ONE).montgomery_limbs(),
            *Fp::FOUR.montgomery_limbs(),
            *Fp::ONE.neg().montgomery_limbs(),
        ];
        for sample in samples {
            let wide_inv = wide::invert_fp(&sample);
            let narrow_inv = narrow::invert_fp(&sample);
            assert_eq!(narrow_inv, wide_inv);
            let product = Fp::from_montgomery(&sample).mul(&Fp::from_montgomery(&narrow_inv));
            assert!(product.eql(&Fp::ONE));
        }
        for _ in 0_u32..64_u32 {
            let raw =
                [rng.draw(), rng.draw(), rng.draw(), rng.draw(), rng.draw(), rng.draw() >> 4_u32];
            let reduced = montgomery::conditional_subtract(&raw, &montgomery::FP_MODULUS);
            if Fp::from_montgomery(&reduced).is_zero() {
                continue;
            }
            let wide_inv = wide::invert_fp(&reduced);
            let narrow_inv = narrow::invert_fp(&reduced);
            assert_eq!(narrow_inv, wide_inv);
            let product = Fp::from_montgomery(&reduced).mul(&Fp::from_montgomery(&narrow_inv));
            assert!(product.eql(&Fp::ONE));
        }
    }
}
