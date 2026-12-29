//! Secp256k1 field arithmetic in eight canonical 32-bit limbs (`[u32; 8]`, 32 bytes) for 32-bit
//! targets, using `u32::carrying_mul_add` (`UMAAL` on Cortex-M33).
//!
//! Every operation maintains canonical form `0 <= value < p = 2^256 - 2^32 - 977`.

use bittensor_timing::Choice;
use zeroize::Zeroizing;

use crate::cast;
use crate::secp256k1::field::{self, FieldArithmetic, FieldCodec, FieldPredicate, FieldSelect};

/// 32-bit limbs of a field element.
pub(crate) const LIMB_COUNT: usize = 8;

/// 32-bit limbs of an unreduced 512-bit product.
const PRODUCT_COUNT: usize = 16;

/// Bytes of one 32-bit big-endian word.
const WORD_BYTES: usize = 4;

/// Low 32-bit constant of `2^256 - p = 2^32 + 977`.
const REDUCTION_LOW: u32 = 977;

/// `p = 2^256 - 2^32 - 977` in 32-bit limbs, least significant first.
const MODULUS: [u32; LIMB_COUNT] = [
    0xFFFF_FC2F,
    0xFFFF_FFFE,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
];

/// Converts four little-endian 64-bit words into eight little-endian 32-bit limbs.
pub(crate) const fn from_words(words: &[u64; field::WORD_COUNT]) -> [u32; LIMB_COUNT] {
    let [w0, w1, w2, w3] = *words;
    [
        cast::truncate_u64_to_u32(w0),
        cast::truncate_u64_to_u32(w0 >> u32::BITS),
        cast::truncate_u64_to_u32(w1),
        cast::truncate_u64_to_u32(w1 >> u32::BITS),
        cast::truncate_u64_to_u32(w2),
        cast::truncate_u64_to_u32(w2 >> u32::BITS),
        cast::truncate_u64_to_u32(w3),
        cast::truncate_u64_to_u32(w3 >> u32::BITS),
    ]
}

impl FieldCodec for [u32; LIMB_COUNT] {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    // reason: barrier keeping 1 out-of-line 32-byte decode copy on Cortex-M33.
    #[inline(never)]
    fn decode(bytes: &[u8; field::ENCODED_BYTES]) -> Option<Self> {
        let mut limbs = Zeroizing::new([0_u32; LIMB_COUNT]);
        let (chunks, _) = bytes.as_chunks::<WORD_BYTES>();
        // reason: 32 big-endian bytes fill 8 limbs, the last chunk in limb 0.
        for (slot, chunk) in limbs.iter_mut().rev().zip(chunks) {
            *slot = u32::from_be_bytes(*chunk);
        }
        let mut borrow = false;
        // reason: both arrays hold `LIMB_COUNT` words.
        for (limb, modulus) in limbs.iter().zip(&MODULUS) {
            let (_, next_borrow) = limb.borrowing_sub(*modulus, borrow);
            borrow = next_borrow;
        }
        if borrow { Some(*limbs) } else { None }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    // reason: barrier keeping 1 out-of-line 32-byte encode copy on Cortex-M33.
    #[inline(never)]
    fn encode(&self) -> [u8; field::ENCODED_BYTES] {
        let mut bytes = [0_u8; field::ENCODED_BYTES];
        let (chunks, _) = bytes.as_chunks_mut::<WORD_BYTES>();
        // reason: 8 limbs fill 8 big-endian 4-byte chunks, limb 0 last.
        for (chunk, limb) in chunks.iter_mut().zip(self.iter().rev()) {
            *chunk = limb.to_be_bytes();
        }
        bytes
    }

    fn to_words(&self) -> [u64; field::WORD_COUNT] {
        let [l0, l1, l2, l3, l4, l5, l6, l7] = *self;
        [
            u64::from(l0) | (u64::from(l1) << u32::BITS),
            u64::from(l2) | (u64::from(l3) << u32::BITS),
            u64::from(l4) | (u64::from(l5) << u32::BITS),
            u64::from(l6) | (u64::from(l7) << u32::BITS),
        ]
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn reduce(&self) -> Self {
        subtract_modulus(self, Choice::from_low_bit(0))
    }
}

impl FieldPredicate for [u32; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn is_zero(&self) -> bool {
        let mut combined: u32 = 0;
        for &limb in self {
            combined |= limb;
        }
        bittensor_timing::is_zero_u32(combined)
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn is_odd(&self) -> bool {
        let [first, ..] = *self;
        let [low, ..] = bittensor_timing::opaque_u32(first).to_le_bytes();
        bittensor_timing::opaque_predicate(low & 1)
    }
}

impl FieldSelect for [u32; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn is_equivalent(&self, right: &Self) -> bool {
        let mut differing: u32 = 0;
        // reason: both arrays hold `LIMB_COUNT` limbs.
        for (&left_limb, &right_limb) in self.iter().zip(right) {
            differing |= left_limb ^ right_limb;
        }
        bittensor_timing::is_zero_u32(differing)
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn conditional_assign(&self, choice: Choice, target: &mut Self) {
        *target = bittensor_timing::select(*self, *target, choice);
    }
}

impl FieldArithmetic for [u32; LIMB_COUNT] {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    // reason: barrier keeping 1 out-of-line 32-byte addition copy on Cortex-M33.
    #[inline(never)]
    fn add(&self, right: &Self) -> Self {
        let mut sum = Zeroizing::new([0_u32; LIMB_COUNT]);
        let mut carry = false;
        // reason: all three arrays hold `LIMB_COUNT` limbs.
        for (slot, (augend, addend)) in sum.iter_mut().zip(self.iter().zip(right)) {
            let (total, next_carry) = augend.carrying_add(*addend, carry);
            *slot = total;
            carry = next_carry;
        }
        subtract_modulus(&sum, Choice::from_low_bit(u8::from(carry)))
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    // reason: barrier keeping 1 out-of-line 32-byte subtraction copy on Cortex-M33.
    #[inline(never)]
    fn sub(&self, right: &Self) -> Self {
        let mut diff = Zeroizing::new([0_u32; LIMB_COUNT]);
        let mut borrow = false;
        // reason: all three arrays hold `LIMB_COUNT` limbs.
        for (slot, (minuend, subtrahend)) in diff.iter_mut().zip(self.iter().zip(right)) {
            let (difference, next_borrow) = minuend.borrowing_sub(*subtrahend, borrow);
            *slot = difference;
            borrow = next_borrow;
        }
        let mut adjusted = Zeroizing::new([0_u32; LIMB_COUNT]);
        let mut carry = false;
        // reason: all three arrays hold `LIMB_COUNT` limbs.
        for (slot, (limb, modulus)) in adjusted.iter_mut().zip(diff.iter().zip(&MODULUS)) {
            let (total, next_carry) = limb.carrying_add(*modulus, carry);
            *slot = total;
            carry = next_carry;
        }
        bittensor_timing::select(*adjusted, *diff, Choice::from_low_bit(u8::from(borrow)))
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn negate(&self) -> Self {
        [0_u32; LIMB_COUNT].sub(self)
    }

    // reason: one out-of-line copy keeps Cortex-M33 code compact and releases its 64-byte product
    // buffer immediately.
    // laws: unverified -- wipes secret state through foreign zeroize crate
    #[inline(never)]
    fn mul(&self, right: &Self) -> Self {
        let mut product = Zeroizing::new([0_u32; PRODUCT_COUNT]);
        for (row, &left_word) in self.iter().enumerate() {
            let mut carry: u32 = 0;
            // reason: `row < 8` and `right` has 8 words, so `product[row..]` covers all 8 writes.
            for (slot, &right_word) in product.iter_mut().skip(row).zip(right) {
                let (low, high) = left_word.carrying_mul_add(right_word, *slot, carry);
                *slot = low;
                carry = high;
            }
            if let Some(top) = product.get_mut(row.wrapping_add(LIMB_COUNT)) {
                *top = carry;
            }
        }
        reduce_product(&product)
    }

    // reason: one out-of-line copy keeps Cortex-M33 code compact and releases its 64-byte product
    // buffer immediately.
    // laws: unverified -- wipes secret state through foreign zeroize crate
    #[inline(never)]
    fn square(&self) -> Self {
        let mut product = Zeroizing::new([0_u32; PRODUCT_COUNT]);
        for (row, &left_word) in self.iter().enumerate() {
            let next = row.wrapping_add(1);
            if let (Some(target), Some(rest)) =
                (product.get_mut(row.wrapping_add(next)..), self.get(next..))
            {
                let mut carry: u32 = 0;
                // reason: `target` has `16 - (2*row + 1)` slots >= `8 - (row + 1) == rest.len()`.
                for (slot, &right_word) in target.iter_mut().zip(rest) {
                    let (low, high) = left_word.carrying_mul_add(right_word, *slot, carry);
                    *slot = low;
                    carry = high;
                }
                if let Some(top) = product.get_mut(row.wrapping_add(LIMB_COUNT)) {
                    *top = carry;
                }
            }
        }
        let mut shift_carry: u32 = 0;
        for word in product.iter_mut().skip(1) {
            let next_carry = *word >> 31_u32;
            *word = (*word << 1_u32) | shift_carry;
            shift_carry = next_carry;
        }
        let mut carry = false;
        let (pairs, _) = product.as_chunks_mut::<2>();
        // reason: 16 words split into 8 `(lo, hi)` pairs, one per diagonal limb square.
        for ([lo, hi], &limb) in pairs.iter_mut().zip(self) {
            let (sq_lo, sq_hi) = limb.carrying_mul_add(limb, 0, 0);
            let (s0, c0) = lo.carrying_add(sq_lo, carry);
            let (s1, c1) = hi.carrying_add(sq_hi, c0);
            *lo = s0;
            *hi = s1;
            carry = c1;
        }
        reduce_product(&product)
    }
}

/// Returns `(value + carry * 2^256) mod p` for `value + carry * 2^256 < 2p`.
fn subtract_modulus(value: &[u32; LIMB_COUNT], carry: Choice) -> [u32; LIMB_COUNT] {
    let mut candidate = Zeroizing::new([0_u32; LIMB_COUNT]);
    let mut borrow = false;
    // reason: all three arrays hold `LIMB_COUNT` limbs.
    for (slot, (limb, modulus)) in candidate.iter_mut().zip(value.iter().zip(&MODULUS)) {
        let (diff, next_borrow) = limb.borrowing_sub(*modulus, borrow);
        *slot = diff;
        borrow = next_borrow;
    }
    let use_candidate = carry.get() | (u8::from(borrow) ^ 1);
    bittensor_timing::select(*candidate, *value, Choice::from_low_bit(use_candidate))
}

/// Reduces a 512-bit product modulo `p = 2^256 - (2^32 + 977)` into canonical `[0, p)`.
// reason: barrier sharing 1 out-of-line 64-byte reduction between `mul` and `square`.
#[inline(never)]
fn reduce_product(product: &[u32; PRODUCT_COUNT]) -> [u32; LIMB_COUNT] {
    let (halves, _) = product.as_chunks::<LIMB_COUNT>();
    let [low, high] = halves else { return [0_u32; LIMB_COUNT] };
    let mut reduced = Zeroizing::new([0_u32; LIMB_COUNT]);
    let mut mul_carry: u32 = 0;
    // Step 1: reduced = low + 977 * high (8 UMAAL instructions).
    // reason: `reduced`, `low`, and `high` each hold `LIMB_COUNT` limbs.
    for (slot, (lo, hi)) in reduced.iter_mut().zip(low.iter().zip(high)) {
        let (word, next_carry) = hi.carrying_mul_add(REDUCTION_LOW, *lo, mul_carry);
        *slot = word;
        mul_carry = next_carry;
    }
    // Step 2: reduced[1..8] += high[0..7], accumulating carry into `hi0..hi1`.
    let mut shift_carry = false;
    // reason: `reduced[1..8]` and `high[0..7]` each hold 7 limbs.
    for (slot, hi) in reduced.iter_mut().skip(1).zip(high.iter()) {
        let (word, next_carry) = slot.carrying_add(*hi, shift_carry);
        *slot = word;
        shift_carry = next_carry;
    }
    let [.., high_top] = *high;
    let (hi0, hi1_flag) = mul_carry.carrying_add(high_top, shift_carry);
    let hi1 = u32::from(hi1_flag);

    // Step 3: fold `(hi0 + hi1 * 2^32) * (2^32 + 977)` into `reduced[0..8]`.
    let (fold0, fc0) = hi0.carrying_mul_add(REDUCTION_LOW, 0, 0);
    let (fold1, fc1) = hi1.carrying_mul_add(REDUCTION_LOW, fc0, hi0);
    let fold2 = hi1.wrapping_add(fc1);

    let [r0, r1, r2, rest @ ..] = &mut *reduced;
    let (s0, c0) = r0.carrying_add(fold0, false);
    *r0 = s0;
    let (s1, c1) = r1.carrying_add(fold1, c0);
    *r1 = s1;
    let (s2, mut carry) = r2.carrying_add(fold2, c1);
    *r2 = s2;
    for limb in rest {
        let (word, next_carry) = limb.carrying_add(0, carry);
        *limb = word;
        carry = next_carry;
    }
    subtract_modulus(&reduced, Choice::from_low_bit(u8::from(carry)))
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;
    use crate::secp256k1::field::limbs64;

    type Limbs32 = [u32; LIMB_COUNT];
    type Limbs64 = [u64; limbs64::LIMB_COUNT];

    fn draw_canonical(random: &mut SplitMix64) -> [u8; field::ENCODED_BYTES] {
        let mut bytes = [0_u8; field::ENCODED_BYTES];
        loop {
            let (chunks, _) = bytes.as_chunks_mut::<8>();
            for chunk in chunks {
                *chunk = random.draw().to_be_bytes();
            }
            if Limbs32::decode(&bytes).is_some() {
                return bytes;
            }
        }
    }

    #[test]
    fn limbs32_agrees_with_limbs64_on_edges() {
        let mut p_minus_1 = [0xFF_u8; field::ENCODED_BYTES];
        p_minus_1[27] = 0xFE;
        p_minus_1[30] = 0xFC;
        p_minus_1[31] = 0x2E;
        let mut p_bytes = p_minus_1;
        p_bytes[31] = 0x2F;
        assert!(Limbs32::decode(&p_bytes).is_none());
        assert!(Limbs32::decode(&[0xFF_u8; field::ENCODED_BYTES]).is_none());

        let mut one = [0_u8; field::ENCODED_BYTES];
        one[31] = 1;
        let mut seven = [0_u8; field::ENCODED_BYTES];
        seven[31] = 7;
        let mut two_32 = [0_u8; field::ENCODED_BYTES];
        two_32[27] = 1;
        let mut two_32_plus_977 = [0_u8; field::ENCODED_BYTES];
        two_32_plus_977[27] = 1;
        two_32_plus_977[30] = 0x03;
        two_32_plus_977[31] = 0xD1;
        let mut high_bit = [0_u8; field::ENCODED_BYTES];
        high_bit[0] = 0x80;
        let mut max_minus_2 = p_minus_1;
        max_minus_2[31] = 0x2D;

        let edges = [
            [0_u8; field::ENCODED_BYTES],
            one,
            seven,
            two_32,
            two_32_plus_977,
            high_bit,
            max_minus_2,
            p_minus_1,
        ];

        for left_bytes in &edges {
            let a32 = Limbs32::decode(left_bytes).unwrap();
            let a64 = Limbs64::decode(left_bytes).unwrap();
            assert_eq!(a32.encode(), a64.encode());
            assert_eq!(a32.reduce().encode(), a64.encode());
            assert_eq!(a32.is_zero(), a64.is_zero());
            assert_eq!(a32.is_odd(), a64.is_odd());
            assert_eq!(a32.negate().encode(), a64.negate().encode());
            assert_eq!(a32.square().encode(), a64.square().encode());
            for right_bytes in &edges {
                let b32 = Limbs32::decode(right_bytes).unwrap();
                let b64 = Limbs64::decode(right_bytes).unwrap();
                assert_eq!(a32.is_equivalent(&b32), a64.is_equivalent(&b64));
                assert_eq!(a32.add(&b32).encode(), a64.add(&b64).encode());
                assert_eq!(a32.sub(&b32).encode(), a64.sub(&b64).encode());
                assert_eq!(a32.mul(&b32).encode(), a64.mul(&b64).encode());
                for bit in [0_u8, 1] {
                    let mut target32 = a32;
                    let mut target64 = a64;
                    b32.conditional_assign(Choice::from_low_bit(bit), &mut target32);
                    b64.conditional_assign(Choice::from_low_bit(bit), &mut target64);
                    assert_eq!(target32.encode(), target64.encode());
                }
            }
        }
    }

    #[test]
    fn limbs32_agrees_with_limbs64_on_ten_thousand_draws() {
        let mut random = SplitMix64::new(0x5EC2_5610_3232_0001);
        for _ in 0_u32..10_000 {
            let left_bytes = draw_canonical(&mut random);
            let right_bytes = draw_canonical(&mut random);
            let a32 = Limbs32::decode(&left_bytes).unwrap();
            let b32 = Limbs32::decode(&right_bytes).unwrap();
            let a64 = Limbs64::decode(&left_bytes).unwrap();
            let b64 = Limbs64::decode(&right_bytes).unwrap();

            assert_eq!(a32.add(&b32).encode(), a64.add(&b64).encode());
            assert_eq!(a32.sub(&b32).encode(), a64.sub(&b64).encode());
            assert_eq!(a32.mul(&b32).encode(), a64.mul(&b64).encode());
            assert_eq!(a32.square().encode(), a64.square().encode());
            assert_eq!(a32.negate().encode(), a64.negate().encode());
            assert_eq!(a32.is_odd(), a64.is_odd());
        }

        let words = [
            0x59F2_815B_16F8_1798_u64,
            0x029B_FCDB_2DCE_28D9,
            0x55A0_6295_CE87_0B07,
            0x79BE_667E_F9DC_BBAC,
        ];
        assert_eq!(from_words(&words).encode(), limbs64::from_words(&words).encode());
    }
}
