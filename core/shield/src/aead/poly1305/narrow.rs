//! 32-bit Poly1305 in fused inline 5x26-bit limbs.

use bittensor_timing::{Choice, Select};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::aead::poly1305;
use crate::{array, cast};

/// Limbs of an accumulator or of r in the 5x26-bit representation.
const LIMBS: usize = 5;

/// Words of the pad s.
const PAD_WORDS: usize = 4;

/// Bytes of one word.
const WORD_BYTES: usize = 4;

/// Bits of a limb.
const LIMB_BITS: u32 = 26;

/// The low 26 bits of a word.
const LIMB_MASK: u32 = 0x03FF_FFFF;

/// The bit above the 128 bits of a block, in the top limb.
const HIGH_BIT: u32 = 1 << 24;

/// The clamping of r, limb by limb.
const R_MASKS: [u32; LIMBS] = [0x03FF_FFFF, 0x03FF_FF03, 0x03FF_C0FF, 0x03F0_3FFF, 0x000F_FFFF];

/// The factor that folds 2^130 back into the low limb as `u32`.
const FOLD_32: u32 = 5;

/// The bits of the second limb that the first word already holds.
const H1_DROP: u32 = 6;

/// The position of the third limb in the second word.
const H2_LIFT: u32 = 20;

/// The bits of the third limb that the second word already holds.
const H2_DROP: u32 = 12;

/// The position of the fourth limb in the third word.
const H3_LIFT: u32 = 14;

/// The bits of the fourth limb that the third word already holds.
const H3_DROP: u32 = 18;

/// The position of the fifth limb in the fourth word.
const H4_LIFT: u32 = 8;

/// The shift of the sign bit of a word.
const SIGN_SHIFT: u32 = 31;

/// The modulus 2^130 - 5 as the value 2^26 subtracted from the top limb of h + 5.
const TOP_LIMB_BIAS: u32 = 1 << LIMB_BITS;

/// The state of one 32-bit Poly1305 computation.
///
/// It is secret; it is wiped on drop.
#[clippy::has_significant_drop]
pub(crate) struct Poly1305 {
    /// The clamped key r.
    multiplier: [u32; LIMBS],
    /// The limbs of r above the lowest, times 5.
    scaled_multiplier: [u32; PAD_WORDS],
    /// The accumulator h.
    accumulator: [u32; LIMBS],
    /// The pad s.
    pad: [u32; PAD_WORDS],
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
        carry_limbs(&mut accumulator);
        let mut reduced = Zeroizing::new([0_u32; LIMBS]);
        add_five(&accumulator, &mut reduced);
        let [_, _, _, _, top] = *reduced;
        let negative = bittensor_timing::opaque_u32(top) >> SIGN_SHIFT;
        let not_below_modulus = Choice::from_low_bit(cast::truncate_u32_to_u8(negative ^ 1));
        let mut selected = Zeroizing::new([0_u32; LIMBS]);
        Select::select_into(&*reduced, &*accumulator, not_below_modulus, &mut selected);
        let mut words = Zeroizing::new([0_u32; PAD_WORDS]);
        pack(&selected, &mut words);
        let (slots, _) = tag.as_chunks_mut::<WORD_BYTES>();
        let mut carry = false;
        // reason: the tag, the packed words and the pad hold `PAD_WORDS` words by their types.
        for ((slot, word), pad) in slots.iter_mut().zip(words.iter()).zip(self.pad) {
            let (sum, carry_out) = word.carrying_add(pad, carry);
            *slot = sum.to_le_bytes();
            carry = carry_out;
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
        self.multiplier = limbs(*r_bytes);
        // reason: both arrays hold `LIMBS` words by their type.
        for (limb, mask) in self.multiplier.iter_mut().zip(R_MASKS) {
            *limb &= mask;
        }
        let [_, rest @ ..] = self.multiplier;
        // reason: `scaled_multiplier` holds the `PAD_WORDS` limbs of r after the lowest.
        for (scaled, limb) in self.scaled_multiplier.iter_mut().zip(rest) {
            // reason: a clamped limb is below 2^26, so five times it is below 2^29.
            *scaled = limb.wrapping_mul(FOLD_32);
        }
        self.accumulator = [0; LIMBS];
        let (pad_words, _) = pad_bytes.as_chunks::<WORD_BYTES>();
        // reason: the pad holds `PAD_WORDS` words by its type.
        for (word, bytes) in self.pad.iter_mut().zip(pad_words) {
            *word = u32::from_le_bytes(*bytes);
        }
    }

    /// Absorbs `blocks` in a single fused inline loop with no per-block out-of-line calls.
    pub(crate) fn absorb_blocks(&mut self, blocks: &[[u8; poly1305::BLOCK_BYTES]]) {
        let [r0, r1, r2, r3, r4] = self.multiplier;
        let [s1, s2, s3, s4] = self.scaled_multiplier;
        let [mut h0, mut h1, mut h2, mut h3, mut h4] = self.accumulator;
        for block in blocks {
            let [b0, b1, b2, b3, b4] = limbs(*block);
            // reason: accumulator limbs are `< 2^27` and block limbs `< 2^26`, so sums fit `u32`.
            let a0 = h0.wrapping_add(b0);
            let a1 = h1.wrapping_add(b1);
            let a2 = h2.wrapping_add(b2);
            let a3 = h3.wrapping_add(b3);
            let a4 = h4.wrapping_add(b4 | HIGH_BIT);
            let input = [a0, a1, a2, a3, a4];
            let d0 = product(&input, &[r0, s4, s3, s2, s1]);
            h0 = cast::truncate_u64_to_u32(d0) & LIMB_MASK;
            let d1 = (d0 >> LIMB_BITS).wrapping_add(product(&input, &[r1, r0, s4, s3, s2]));
            h1 = cast::truncate_u64_to_u32(d1) & LIMB_MASK;
            let d2 = (d1 >> LIMB_BITS).wrapping_add(product(&input, &[r2, r1, r0, s4, s3]));
            h2 = cast::truncate_u64_to_u32(d2) & LIMB_MASK;
            let d3 = (d2 >> LIMB_BITS).wrapping_add(product(&input, &[r3, r2, r1, r0, s4]));
            h3 = cast::truncate_u64_to_u32(d3) & LIMB_MASK;
            let d4 = (d3 >> LIMB_BITS).wrapping_add(product(&input, &[r4, r3, r2, r1, r0]));
            h4 = cast::truncate_u64_to_u32(d4) & LIMB_MASK;
            let carry = cast::truncate_u64_to_u32(d4 >> LIMB_BITS);
            // reason: carry out of limb 4 is `< 2^30`, so `5 * carry + h0` fits `u32`.
            h0 = h0.wrapping_add(carry.wrapping_mul(FOLD_32));
            h1 = h1.wrapping_add(h0 >> LIMB_BITS);
            h0 &= LIMB_MASK;
        }
        self.accumulator = [h0, h1, h2, h3, h4];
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

/// The five 26-bit limbs of the little-endian 128-bit value in `bytes`.
const fn limbs(bytes: [u8; poly1305::BLOCK_BYTES]) -> [u32; LIMBS] {
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] = bytes;
    let w0 = u32::from_le_bytes([b0, b1, b2, b3]);
    let w1 = u32::from_le_bytes([b4, b5, b6, b7]);
    let w2 = u32::from_le_bytes([b8, b9, b10, b11]);
    let w3 = u32::from_le_bytes([b12, b13, b14, b15]);
    [
        w0 & LIMB_MASK,
        ((w0 >> LIMB_BITS) | (w1 << H1_DROP)) & LIMB_MASK,
        ((w1 >> H2_LIFT) | (w2 << H2_DROP)) & LIMB_MASK,
        ((w2 >> H3_LIFT) | (w3 << H3_DROP)) & LIMB_MASK,
        w3 >> H4_LIFT,
    ]
}

/// The sum of the products of the multiplicand limbs with `factors`.
fn product(input: &[u32; LIMBS], factors: &[u32; LIMBS]) -> u64 {
    let mut sum: u64 = 0;
    // reason: both arrays hold `LIMBS` limbs by their type.
    for (limb, factor) in input.iter().zip(factors) {
        // reason: each limb is below 2^27 and each factor below 2^29, so five products stay
        // below 2^59.
        sum = sum.wrapping_add(u64::from(*limb).wrapping_mul(u64::from(*factor)));
    }
    sum
}

/// Propagates the carries of `h` from the second limb on.
const fn carry_limbs(accumulator: &mut [u32; LIMBS]) {
    let [h0, h1, h2, h3, h4] = accumulator;
    carry_into(h1, h2);
    carry_into(h2, h3);
    carry_into(h3, h4);
    let carry = *h4 >> LIMB_BITS;
    *h4 &= LIMB_MASK;
    // reason: the carry is at most a few units, and five times it added to a limb below 2^26
    // stays below 2^32.
    *h0 = h0.wrapping_add(carry.wrapping_mul(FOLD_32));
    carry_into(h0, h1);
}

/// Moves the bits of `limb` above 26 into `next`.
const fn carry_into(limb: &mut u32, next: &mut u32) {
    let carry = *limb >> LIMB_BITS;
    *limb &= LIMB_MASK;
    // reason: a limb below 2^27 plus a carry of a few units stays below 2^32.
    *next = next.wrapping_add(carry);
}

/// Writes `h + 5 - 2^130` into `reduced`.
fn add_five(accumulator: &[u32; LIMBS], reduced: &mut [u32; LIMBS]) {
    let [low @ .., h4] = accumulator;
    let [reduced_low @ .., top] = reduced;
    let mut carry = FOLD_32;
    // reason: both arrays hold the four low limbs by their type.
    for (slot, limb) in reduced_low.iter_mut().zip(low) {
        // reason: a limb below 2^26 plus a carry of at most 5 stays below 2^32.
        let sum = limb.wrapping_add(carry);
        carry = sum >> LIMB_BITS;
        *slot = sum & LIMB_MASK;
    }
    // reason: the top limb wraps below zero exactly when h is below the modulus.
    *top = h4.wrapping_add(carry).wrapping_sub(TOP_LIMB_BIAS);
}

/// Packs the five limbs of `h` into the four words of its low 128 bits.
const fn pack(accumulator: &[u32; LIMBS], words: &mut [u32; PAD_WORDS]) {
    let [h0, h1, h2, h3, h4] = *accumulator;
    let [w0, w1, w2, w3] = words;
    *w0 = h0 | (h1 << LIMB_BITS);
    *w1 = (h1 >> H1_DROP) | (h2 << H2_LIFT);
    *w2 = (h2 >> H2_DROP) | (h3 << H3_LIFT);
    *w3 = (h3 >> H3_DROP) | (h4 << H4_LIFT);
}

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
