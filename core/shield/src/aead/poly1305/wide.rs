//! 64-bit Poly1305 in 3x44-bit limbs (44/44/42-bit representation, 9 `u64 * u64 -> u128`
//! multiplies per 16-byte block).

use bittensor_timing::{Choice, Select};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::aead::poly1305;
use crate::{array, cast};

/// The factor that folds 2^130 back into the low limb: 2^130 = 5 mod p.
const FOLD: u64 = 5;

/// Limbs of an accumulator or of r in the 44/44/42-bit representation.
const LIMBS: usize = 3;

/// Words of the pad s.
const PAD_WORDS: usize = 2;

/// Bytes of one 64-bit word.
const WORD_BYTES: usize = 8;

/// Bits of the low and middle limbs.
const LIMB_BITS: u32 = 44;

/// Bits of the top limb.
const TOP_BITS: u32 = 42;

/// Low 44 bits mask.
const MASK_44: u64 = 0x0FFF_FFFF_FFFF;

/// Low 42 bits mask.
const MASK_42: u64 = 0x03FF_FFFF_FFFF;

/// The bit above the 128 bits of a block (`2^128 = 2^(88 + 40)`).
const HIGH_BIT: u64 = 1 << 40;

/// RFC 8439 clamp mask for the low 64 bits of r.
const CLAMP_LO: u64 = 0x0FFF_FFFC_0FFF_FFFF;

/// RFC 8439 clamp mask for the high 64 bits of r.
const CLAMP_HI: u64 = 0x0FFF_FFFC_0FFF_FFFC;

/// Fold factor for 2^132 mod (2^130 - 5): `4 * 5 = 20`.
const FOLD_44: u64 = 20;

/// The value `2^42` subtracted from the top limb of `h + 5` to test `h >= p`.
const TOP_BIAS: u64 = 1 << TOP_BITS;

/// The state of one 64-bit Poly1305 computation.
///
/// It is secret; it is wiped on drop.
#[clippy::has_significant_drop]
pub(crate) struct Poly1305 {
    /// Clamped key r in `[r0, r1, r2]` (44, 44, 36 bits).
    multiplier: [u64; LIMBS],
    /// `[r1 * 20, r2 * 20]` pre-scaled for 2^132 folding.
    scaled_multiplier: [u64; PAD_WORDS],
    /// Accumulator h in `[h0, h1, h2]`.
    accumulator: [u64; LIMBS],
    /// Pad s as two little-endian `u64` words.
    pad: [u64; PAD_WORDS],
}

impl Poly1305 {
    /// The zero state, to be written in its place.
    pub(crate) const EMPTY: Self = Self {
        multiplier: [0; LIMBS],
        scaled_multiplier: [0; PAD_WORDS],
        accumulator: [0; LIMBS],
        pad: [0; PAD_WORDS],
    };

    /// Writes the tag into `tag`: h fully reduced modulo 2^130 - 5, with the reduction chosen
    /// without a branch, plus the pad modulo 2^128.
    // reason: timing barrier keeping the final reduction in its own arithmetic boundary.
    #[inline(never)]
    pub(crate) fn finalize(&self, tag: &mut [u8; poly1305::BLOCK_BYTES]) {
        let mut accumulator = Zeroizing::new(self.accumulator);
        let [h0, h1, h2] = &mut *accumulator;
        // reason: carries are at most 1 after the first fold, so every addition fits `u64`.
        let carry1 = *h1 >> LIMB_BITS;
        *h1 &= MASK_44;
        *h2 = h2.wrapping_add(carry1);
        let carry2 = *h2 >> TOP_BITS;
        *h2 &= MASK_42;
        *h0 = h0.wrapping_add(carry2.wrapping_mul(FOLD));
        let carry0 = *h0 >> LIMB_BITS;
        *h0 &= MASK_44;
        *h1 = h1.wrapping_add(carry0);
        let carry1_final = *h1 >> LIMB_BITS;
        *h1 &= MASK_44;
        *h2 = h2.wrapping_add(carry1_final);

        let g0_raw = h0.wrapping_add(FOLD);
        let g0_carry = g0_raw >> LIMB_BITS;
        let g0 = g0_raw & MASK_44;
        let g1_raw = h1.wrapping_add(g0_carry);
        let g1_carry = g1_raw >> LIMB_BITS;
        let g1 = g1_raw & MASK_44;
        let g2 = h2.wrapping_add(g1_carry).wrapping_sub(TOP_BIAS);
        let reduced = Zeroizing::new([g0, g1, g2]);
        let negative = bittensor_timing::opaque_u64(g2) >> 63_u32;
        let not_below_modulus = Choice::from_low_bit(cast::truncate_u64_to_u8(negative ^ 1));
        let mut selected = Zeroizing::new([0_u64; LIMBS]);
        Select::select_into(&*reduced, &*accumulator, not_below_modulus, &mut selected);
        let [s0, s1, s2] = *selected;
        let lo = s0 | (s1 << LIMB_BITS);
        let hi = (s1 >> 20_u32) | (s2 << 24_u32);
        let [pad0, pad1] = self.pad;
        let (t0, carry) = lo.carrying_add(pad0, false);
        let (t1, _) = hi.carrying_add(pad1, carry);
        if let Some((out_lo, out_hi)) = tag.split_first_chunk_mut::<WORD_BYTES>()
            && let Some(out_hi) = out_hi.as_mut_array::<WORD_BYTES>()
        {
            *out_lo = t0.to_le_bytes();
            *out_hi = t1.to_le_bytes();
        }
    }

    /// Starts a computation under the one-time `key`.
    // reason: timing barrier keeping the key load in its own arithmetic boundary.
    #[inline(never)]
    pub(crate) fn initialize(&mut self, key: &[u8; poly1305::KEY_BYTES]) {
        let (r_bytes, pad_bytes) = array::split::<
            { poly1305::BLOCK_BYTES },
            { poly1305::BLOCK_BYTES },
            { poly1305::KEY_BYTES },
        >(key);
        let (r_lo_bytes, r_hi_bytes) =
            array::split::<WORD_BYTES, WORD_BYTES, { poly1305::BLOCK_BYTES }>(r_bytes);
        let r_lo = u64::from_le_bytes(*r_lo_bytes) & CLAMP_LO;
        let r_hi = u64::from_le_bytes(*r_hi_bytes) & CLAMP_HI;
        let r0 = r_lo & MASK_44;
        let r1 = ((r_lo >> LIMB_BITS) | (r_hi << 20_u32)) & MASK_44;
        let r2 = r_hi >> 24_u32;
        self.multiplier = [r0, r1, r2];
        // reason: `r1 < 2^44` and `r2 < 2^36`, so `20 * r1 < 2^49` and `20 * r2 < 2^41`.
        self.scaled_multiplier = [r1.wrapping_mul(FOLD_44), r2.wrapping_mul(FOLD_44)];
        self.accumulator = [0; LIMBS];
        let (p_lo_bytes, p_hi_bytes) =
            array::split::<WORD_BYTES, WORD_BYTES, { poly1305::BLOCK_BYTES }>(pad_bytes);
        self.pad = [u64::from_le_bytes(*p_lo_bytes), u64::from_le_bytes(*p_hi_bytes)];
    }

    /// Absorbs `blocks`, each a full block of the message, keeping the accumulator in
    /// registers across the loop (9 `u64 * u64 -> u128` multiplies per block).
    pub(crate) fn absorb_blocks(&mut self, blocks: &[[u8; poly1305::BLOCK_BYTES]]) {
        let [r0, r1, r2] = self.multiplier;
        let [s1, s2] = self.scaled_multiplier;
        let [mut h0, mut h1, mut h2] = self.accumulator;
        let (r0, r1, r2) = (u128::from(r0), u128::from(r1), u128::from(r2));
        let (s1, s2) = (u128::from(s1), u128::from(s2));
        for block in blocks {
            let (lo_bytes, hi_bytes) =
                array::split::<WORD_BYTES, WORD_BYTES, { poly1305::BLOCK_BYTES }>(block);
            let lo = u64::from_le_bytes(*lo_bytes);
            let hi = u64::from_le_bytes(*hi_bytes);
            let m0 = lo & MASK_44;
            let m1 = ((lo >> LIMB_BITS) | (hi << 20_u32)) & MASK_44;
            let m2 = (hi >> 24_u32) | HIGH_BIT;
            // reason: limbs before adding are `< 2^44 + 128` (`h0, h1`) and `< 2^42` (`h2`),
            // so the sums stay `< 2^45`, `< 2^45`, `< 2^43` and every product sum stays `< 2^93`.
            let a0 = u128::from(h0.wrapping_add(m0));
            let a1 = u128::from(h1.wrapping_add(m1));
            let a2 = u128::from(h2.wrapping_add(m2));
            let d0 = a0
                .wrapping_mul(r0)
                .wrapping_add(a1.wrapping_mul(s2))
                .wrapping_add(a2.wrapping_mul(s1));
            let d1_base = a0
                .wrapping_mul(r1)
                .wrapping_add(a1.wrapping_mul(r0))
                .wrapping_add(a2.wrapping_mul(s2));
            let d2_base = a0
                .wrapping_mul(r2)
                .wrapping_add(a1.wrapping_mul(r1))
                .wrapping_add(a2.wrapping_mul(r0));
            let c0 = d0 >> LIMB_BITS;
            h0 = cast::truncate_u128_to_u64(d0) & MASK_44;
            let d1 = d1_base.wrapping_add(c0);
            let c1 = d1 >> LIMB_BITS;
            h1 = cast::truncate_u128_to_u64(d1) & MASK_44;
            let d2 = d2_base.wrapping_add(c1);
            let c2 = d2 >> TOP_BITS;
            h2 = cast::truncate_u128_to_u64(d2) & MASK_42;
            // reason: `c2 < 2^48`, so `c2 * 5 < 2^51` and adding to `h0 < 2^44` fits `u64`.
            h0 = h0.wrapping_add(cast::truncate_u128_to_u64(c2).wrapping_mul(FOLD));
            let c3 = h0 >> LIMB_BITS;
            h0 &= MASK_44;
            h1 = h1.wrapping_add(c3);
        }
        self.accumulator = [h0, h1, h2];
    }
}

impl Zeroize for Poly1305 {
    // laws: unverified -- wipes Poly1305 state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.multiplier.zeroize();
        self.scaled_multiplier.zeroize();
        self.accumulator.zeroize();
        self.pad.zeroize();
    }
}

impl Drop for Poly1305 {
    // laws: unverified -- wipes Poly1305 state on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Poly1305 {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wipe_zeroes_every_field() {
        let mut mac = Poly1305::EMPTY;
        mac.initialize(&[0xA5; poly1305::KEY_BYTES]);
        mac.absorb_blocks(&[[0x5A; poly1305::BLOCK_BYTES]]);
        mac.zeroize();
        let keys_zero = mac.multiplier == [0; LIMBS] && mac.scaled_multiplier == [0; PAD_WORDS];
        let state_zero = mac.accumulator == [0; LIMBS] && mac.pad == [0; PAD_WORDS];
        assert!(keys_zero && state_zero);
    }
}
