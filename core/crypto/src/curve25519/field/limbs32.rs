//! Curve25519 field arithmetic in ten limbs of alternating 26 and 25 bits (`radix 2^25.5`) for
//! 32-bit targets.
//!
//! Every temporary holding secret-derived values is wiped before returning.

use core::array;

use bittensor_timing::Choice;
use zeroize::Zeroizing;

use crate::cast;
use crate::curve25519::field::{self, FieldCodec, FieldLinear, FieldProduct, FieldSelect};

/// Limbs of a 32-bit radix-2^25.5 field element.
pub(crate) const LIMB_COUNT: usize = 10;

/// Little-endian 32-bit words of a packed 255-bit field element.
pub(crate) const PACKED_WORDS: usize = 8;

/// Columns produced by each four-column multiplication helper.
const QUAD_COLS: usize = 4;

/// Columns produced by the five-column squaring helper and scaled top limbs.
const HALF_COLS: usize = 5;

/// Bits of an even-indexed limb in reduced form.
const EVEN_BITS: u32 = 26;

/// Bits of an odd-indexed limb in reduced form.
const ODD_BITS: u32 = 25;

/// Mask of a 26-bit even limb.
const MASK26: u32 = (1_u32 << EVEN_BITS) - 1;

/// Mask of a 25-bit odd limb.
const MASK25: u32 = (1_u32 << ODD_BITS) - 1;

/// Wide mask of a 26-bit limb for compile-time conversion from 51-bit limbs.
const MASK26_WIDE: u64 = (1_u64 << EVEN_BITS) - 1;

/// Wide mask of a 25-bit limb for compile-time conversion from 51-bit limbs.
const MASK25_WIDE: u64 = (1_u64 << ODD_BITS) - 1;

/// `2^255 mod p`: carries out of limb 9 fold into limb 0 multiplied by this.
const TOP_CARRY_FACTOR: u32 = 19;

/// Wide `TOP_CARRY_FACTOR` for 64-bit carry folding and compile-time conversion.
const TOP_CARRY_FACTOR_WIDE: u64 = 19;

/// Limb 0 of `8p`, added before subtraction so no limb underflows.
const BIAS_LIMB_0: u32 = (1_u32 << 29) - 152;

/// Even limbs (2, 4, 6, 8) of `8p`.
const BIAS_EVEN: u32 = (1_u32 << 29) - 8;

/// Odd limbs (1, 3, 5, 7, 9) of `8p`.
const BIAS_ODD: u32 = (1_u32 << 28) - 8;

/// Bytes per 32-bit little-endian word of an encoding.
const WORD_BYTES: usize = 4;

/// Shift amounts for packing and unpacking the 10 radix-2^25.5 limbs into 8 little-endian words.
const SHIFT_6: u32 = 6;
/// See [`SHIFT_6`].
const SHIFT_7: u32 = 7;
/// See [`SHIFT_6`].
const SHIFT_12: u32 = 12;
/// See [`SHIFT_6`].
const SHIFT_13: u32 = 13;
/// See [`SHIFT_6`].
const SHIFT_19: u32 = 19;
/// See [`SHIFT_6`].
const SHIFT_20: u32 = 20;
/// See [`SHIFT_6`].
const SHIFT_25: u32 = 25;
/// See [`SHIFT_6`].
const SHIFT_26: u32 = 26;

/// Converts five 51-bit limbs into ten reduced radix-2^25.5 limbs at compile time.
pub(crate) const fn from_radix51(limbs: &[u64; field::RADIX51_LIMB_COUNT]) -> [u32; LIMB_COUNT] {
    let [l0, l1, l2, l3, l4] = *limbs;
    let mut d0 = l0 & MASK26_WIDE;
    let mut d1 = l0 >> EVEN_BITS;
    let mut d2 = l1 & MASK26_WIDE;
    let mut d3 = l1 >> EVEN_BITS;
    let mut d4 = l2 & MASK26_WIDE;
    let mut d5 = l2 >> EVEN_BITS;
    let mut d6 = l3 & MASK26_WIDE;
    let mut d7 = l3 >> EVEN_BITS;
    let mut d8 = l4 & MASK26_WIDE;
    let mut d9 = l4 >> EVEN_BITS;

    let mut carry = d1 >> ODD_BITS;
    d1 &= MASK25_WIDE;
    d2 = d2.wrapping_add(carry);
    carry = d2 >> EVEN_BITS;
    d2 &= MASK26_WIDE;
    d3 = d3.wrapping_add(carry);
    carry = d3 >> ODD_BITS;
    d3 &= MASK25_WIDE;
    d4 = d4.wrapping_add(carry);
    carry = d4 >> EVEN_BITS;
    d4 &= MASK26_WIDE;
    d5 = d5.wrapping_add(carry);
    carry = d5 >> ODD_BITS;
    d5 &= MASK25_WIDE;
    d6 = d6.wrapping_add(carry);
    carry = d6 >> EVEN_BITS;
    d6 &= MASK26_WIDE;
    d7 = d7.wrapping_add(carry);
    carry = d7 >> ODD_BITS;
    d7 &= MASK25_WIDE;
    d8 = d8.wrapping_add(carry);
    carry = d8 >> EVEN_BITS;
    d8 &= MASK26_WIDE;
    d9 = d9.wrapping_add(carry);
    carry = d9 >> ODD_BITS;
    d9 &= MASK25_WIDE;
    d0 = d0.wrapping_add(carry.wrapping_mul(TOP_CARRY_FACTOR_WIDE));
    carry = d0 >> EVEN_BITS;
    d0 &= MASK26_WIDE;
    d1 = d1.wrapping_add(carry);
    carry = d1 >> ODD_BITS;
    d1 &= MASK25_WIDE;
    d2 = d2.wrapping_add(carry);

    [
        cast::truncate_u64_to_u32(d0),
        cast::truncate_u64_to_u32(d1),
        cast::truncate_u64_to_u32(d2),
        cast::truncate_u64_to_u32(d3),
        cast::truncate_u64_to_u32(d4),
        cast::truncate_u64_to_u32(d5),
        cast::truncate_u64_to_u32(d6),
        cast::truncate_u64_to_u32(d7),
        cast::truncate_u64_to_u32(d8),
        cast::truncate_u64_to_u32(d9),
    ]
}

/// Propagates carries through ten radix-2^25.5 limbs in a `const` context, returning the
/// reduced limbs and the carry out of limb 9.
const fn carry_const_limbs(limbs: &[u32; LIMB_COUNT]) -> ([u32; LIMB_COUNT], u32) {
    let [mut h0, mut h1, mut h2, mut h3, mut h4, mut h5, mut h6, mut h7, mut h8, mut h9] = *limbs;
    let mut carry = h0 >> EVEN_BITS;
    h0 &= MASK26;
    h1 = h1.wrapping_add(carry);
    carry = h1 >> ODD_BITS;
    h1 &= MASK25;
    h2 = h2.wrapping_add(carry);
    carry = h2 >> EVEN_BITS;
    h2 &= MASK26;
    h3 = h3.wrapping_add(carry);
    carry = h3 >> ODD_BITS;
    h3 &= MASK25;
    h4 = h4.wrapping_add(carry);
    carry = h4 >> EVEN_BITS;
    h4 &= MASK26;
    h5 = h5.wrapping_add(carry);
    carry = h5 >> ODD_BITS;
    h5 &= MASK25;
    h6 = h6.wrapping_add(carry);
    carry = h6 >> EVEN_BITS;
    h6 &= MASK26;
    h7 = h7.wrapping_add(carry);
    carry = h7 >> ODD_BITS;
    h7 &= MASK25;
    h8 = h8.wrapping_add(carry);
    carry = h8 >> EVEN_BITS;
    h8 &= MASK26;
    h9 = h9.wrapping_add(carry);
    carry = h9 >> ODD_BITS;
    h9 &= MASK25;
    ([h0, h1, h2, h3, h4, h5, h6, h7, h8, h9], carry)
}

/// Converts five 51-bit limbs into canonical 255-bit little-endian `[u32; 8]` words below `p`.
pub(crate) const fn pack_radix51(limbs: &[u64; field::RADIX51_LIMB_COUNT]) -> [u32; PACKED_WORDS] {
    let ([mut h0, mut h1, h2, h3, h4, h5, h6, h7, h8, h9], top_carry) =
        carry_const_limbs(&from_radix51(limbs));
    h0 = h0.wrapping_add(top_carry.wrapping_mul(TOP_CARRY_FACTOR));
    let carry0 = h0 >> EVEN_BITS;
    h0 &= MASK26;
    h1 = h1.wrapping_add(carry0);
    let mut quotient = h0.wrapping_add(TOP_CARRY_FACTOR) >> EVEN_BITS;
    quotient = h1.wrapping_add(quotient) >> ODD_BITS;
    quotient = h2.wrapping_add(quotient) >> EVEN_BITS;
    quotient = h3.wrapping_add(quotient) >> ODD_BITS;
    quotient = h4.wrapping_add(quotient) >> EVEN_BITS;
    quotient = h5.wrapping_add(quotient) >> ODD_BITS;
    quotient = h6.wrapping_add(quotient) >> EVEN_BITS;
    quotient = h7.wrapping_add(quotient) >> ODD_BITS;
    quotient = h8.wrapping_add(quotient) >> EVEN_BITS;
    quotient = h9.wrapping_add(quotient) >> ODD_BITS;
    h0 = h0.wrapping_add(quotient.wrapping_mul(TOP_CARRY_FACTOR));
    let ([r0, r1, r2, r3, r4, r5, r6, r7, r8, r9], _) =
        carry_const_limbs(&[h0, h1, h2, h3, h4, h5, h6, h7, h8, h9]);
    [
        r0 | (r1 << SHIFT_26),
        (r1 >> SHIFT_6) | (r2 << SHIFT_19),
        (r2 >> SHIFT_13) | (r3 << SHIFT_13),
        (r3 >> SHIFT_19) | (r4 << SHIFT_6),
        r5 | (r6 << SHIFT_25),
        (r6 >> SHIFT_7) | (r7 << SHIFT_19),
        (r7 >> SHIFT_13) | (r8 << SHIFT_12),
        (r8 >> SHIFT_20) | (r9 << SHIFT_6),
    ]
}

/// Unpacks eight little-endian 32-bit words into ten radix-2^25.5 limbs.
pub(crate) const fn from_packed_words(words: &[u32; PACKED_WORDS]) -> [u32; LIMB_COUNT] {
    let [w0, w1, w2, w3, w4, w5, w6, w7] = *words;
    [
        w0 & MASK26,
        ((w0 >> SHIFT_26) | (w1 << SHIFT_6)) & MASK25,
        ((w1 >> SHIFT_19) | (w2 << SHIFT_13)) & MASK26,
        ((w2 >> SHIFT_13) | (w3 << SHIFT_19)) & MASK25,
        (w3 >> SHIFT_6) & MASK26,
        w4 & MASK25,
        ((w4 >> SHIFT_25) | (w5 << SHIFT_7)) & MASK26,
        ((w5 >> SHIFT_19) | (w6 << SHIFT_13)) & MASK25,
        ((w6 >> SHIFT_12) | (w7 << SHIFT_20)) & MASK26,
        (w7 >> SHIFT_6) & MASK25,
    ]
}

impl FieldCodec for [u32; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    // reason: barrier keeping the 32-byte unpack out of Cortex-M33 decoding frames.
    #[inline(never)]
    fn from_bytes(bytes: &[u8; field::ENCODED_BYTES]) -> Self {
        let (chunks, _) = bytes.as_chunks::<WORD_BYTES>();
        let [c0, c1, c2, c3, c4, c5, c6, c7] = chunks else { return [0_u32; LIMB_COUNT] };
        from_packed_words(&[
            u32::from_le_bytes(*c0),
            u32::from_le_bytes(*c1),
            u32::from_le_bytes(*c2),
            u32::from_le_bytes(*c3),
            u32::from_le_bytes(*c4),
            u32::from_le_bytes(*c5),
            u32::from_le_bytes(*c6),
            u32::from_le_bytes(*c7),
        ])
    }

    // reason: one out-of-line copy releases its 40-byte reduction buffer immediately and avoids
    // inflating `ed25519::encode` and `ed25519::verify` frames on Cortex-M33.
    // laws: unverified -- wipes secret state through foreign zeroize crate
    #[inline(never)]
    fn encode(&self) -> [u8; field::ENCODED_BYTES] {
        let words = self.to_canonical_words();
        let mut bytes = [0_u8; field::ENCODED_BYTES];
        let (chunks, _) = bytes.as_chunks_mut::<8>();
        // reason: four 64-bit little-endian words fill the 32-byte encoding.
        for (chunk, word) in chunks.iter_mut().zip(words) {
            *chunk = word.to_le_bytes();
        }
        bytes
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn to_canonical_words(&self) -> [u64; field::CANONICAL_WORDS] {
        let mut reduced = Zeroizing::new(*self);
        reduce_in_place(&mut reduced);
        let [h0, h1, h2, h3, h4, h5, h6, h7, h8, h9] = *reduced;
        let w0 = h0 | (h1 << SHIFT_26);
        let w1 = (h1 >> SHIFT_6) | (h2 << SHIFT_19);
        let w2 = (h2 >> SHIFT_13) | (h3 << SHIFT_13);
        let w3 = (h3 >> SHIFT_19) | (h4 << SHIFT_6);
        let w4 = h5 | (h6 << SHIFT_25);
        let w5 = (h6 >> SHIFT_7) | (h7 << SHIFT_19);
        let w6 = (h7 >> SHIFT_13) | (h8 << SHIFT_12);
        let w7 = (h8 >> SHIFT_20) | (h9 << SHIFT_6);
        [
            u64::from(w0) | (u64::from(w1) << u32::BITS),
            u64::from(w2) | (u64::from(w3) << u32::BITS),
            u64::from(w4) | (u64::from(w5) << u32::BITS),
            u64::from(w6) | (u64::from(w7) << u32::BITS),
        ]
    }

    fn from_canonical_words(words: &[u64; field::CANONICAL_WORDS]) -> Self {
        let [q0, q1, q2, q3] = *words;
        let w0 = cast::truncate_u64_to_u32(q0);
        let w1 = cast::truncate_u64_to_u32(q0 >> u32::BITS);
        let w2 = cast::truncate_u64_to_u32(q1);
        let w3 = cast::truncate_u64_to_u32(q1 >> u32::BITS);
        let w4 = cast::truncate_u64_to_u32(q2);
        let w5 = cast::truncate_u64_to_u32(q2 >> u32::BITS);
        let w6 = cast::truncate_u64_to_u32(q3);
        let w7 = cast::truncate_u64_to_u32(q3 >> u32::BITS);
        [
            w0 & MASK26,
            ((w0 >> SHIFT_26) | (w1 << SHIFT_6)) & MASK25,
            ((w1 >> SHIFT_19) | (w2 << SHIFT_13)) & MASK26,
            ((w2 >> SHIFT_13) | (w3 << SHIFT_19)) & MASK25,
            (w3 >> SHIFT_6) & MASK26,
            w4 & MASK25,
            ((w4 >> SHIFT_25) | (w5 << SHIFT_7)) & MASK26,
            ((w5 >> SHIFT_19) | (w6 << SHIFT_13)) & MASK25,
            ((w6 >> SHIFT_12) | (w7 << SHIFT_20)) & MASK26,
            (w7 >> SHIFT_6) & MASK25,
        ]
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    // reason: one out-of-line copy keeps its 40-byte reduction buffer out of caller frames.
    #[inline(never)]
    fn is_zero(&self) -> bool {
        let mut reduced = Zeroizing::new(*self);
        reduce_in_place(&mut reduced);
        let mut combined: u32 = 0;
        for limb in reduced.iter() {
            combined |= *limb;
        }
        bittensor_timing::is_zero_u32(combined)
    }
}

impl FieldLinear for [u32; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn add_into(&self, right: &Self, output: &mut Self) {
        // reason: all three arrays hold `LIMB_COUNT` limbs by their types.
        for ((out_limb, left_limb), right_limb) in output.iter_mut().zip(self).zip(right) {
            let [left_word] = bittensor_timing::read_opaque(array::from_ref(left_limb));
            let [right_word] = bittensor_timing::read_opaque(array::from_ref(right_limb));
            *out_limb = left_word.wrapping_add(right_word);
        }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    // reason: barrier keeping the 40-byte subtraction out of line across Cortex-M33 point formulas.
    #[inline(never)]
    fn sub_into(&self, right: &Self, output: &mut Self) {
        let (left_pairs, _) = self.as_chunks::<2>();
        let (right_pairs, _) = right.as_chunks::<2>();
        let (out_pairs, _) = output.as_chunks_mut::<2>();
        let mut even_bias = BIAS_LIMB_0;
        let mut carry: u32 = 0;
        // reason: all three arrays split into five even/odd limb pairs by their types.
        for (([out_e, out_o], [left_e, left_o]), [right_e, right_o]) in
            out_pairs.iter_mut().zip(left_pairs).zip(right_pairs)
        {
            let [le] = bittensor_timing::read_opaque(array::from_ref(left_e));
            let [re] = bittensor_timing::read_opaque(array::from_ref(right_e));
            let biased_e = le.wrapping_add(even_bias).wrapping_sub(re).wrapping_add(carry);
            *out_e = biased_e & MASK26;
            let [lo] = bittensor_timing::read_opaque(array::from_ref(left_o));
            let [ro] = bittensor_timing::read_opaque(array::from_ref(right_o));
            let biased_o =
                lo.wrapping_add(BIAS_ODD).wrapping_sub(ro).wrapping_add(biased_e >> EVEN_BITS);
            *out_o = biased_o & MASK25;
            carry = biased_o >> ODD_BITS;
            even_bias = BIAS_EVEN;
        }
        let [first, ..] = output;
        *first = first.wrapping_add(TOP_CARRY_FACTOR.wrapping_mul(carry));
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    // reason: barrier keeping the 40-byte negation out of line for cold callers.
    #[inline(never)]
    fn neg(&self) -> Self {
        let mut output = [0_u32; LIMB_COUNT];
        let (in_pairs, _) = self.as_chunks::<2>();
        let (out_pairs, _) = output.as_chunks_mut::<2>();
        let mut even_bias = BIAS_LIMB_0;
        let mut carry: u32 = 0;
        // reason: both arrays split into five even/odd limb pairs by their types.
        for ([out_e, out_o], [in_e, in_o]) in out_pairs.iter_mut().zip(in_pairs) {
            let biased_e = even_bias.wrapping_sub(*in_e).wrapping_add(carry);
            *out_e = biased_e & MASK26;
            let biased_o = BIAS_ODD.wrapping_sub(*in_o).wrapping_add(biased_e >> EVEN_BITS);
            *out_o = biased_o & MASK25;
            carry = biased_o >> ODD_BITS;
            even_bias = BIAS_EVEN;
        }
        let [first, ..] = &mut output;
        *first = first.wrapping_add(TOP_CARRY_FACTOR.wrapping_mul(carry));
        output
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn weak_carry_in_place(&mut self) {
        weak_carry_in_place_inner(self);
    }
}

impl FieldSelect for [u32; LIMB_COUNT] {
    type Mask = u32;

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn mask_of(&self, choice: Choice) -> Self::Mask {
        u32::from(bittensor_timing::opaque(choice.get())).wrapping_neg()
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn conditional_assign_masked(&self, mask: Self::Mask, target: &mut Self) {
        // reason: both arrays hold `LIMB_COUNT` limbs by their types.
        for (target_limb, source_limb) in target.iter_mut().zip(self) {
            *target_limb ^= mask & (*target_limb ^ *source_limb);
        }
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn conditional_swap(&mut self, right: &mut Self, choice: Choice) {
        let mask = self.mask_of(choice);
        // reason: both arrays hold `LIMB_COUNT` limbs by their types.
        for (left_limb, right_limb) in self.iter_mut().zip(right.iter_mut()) {
            let delta = mask & (*left_limb ^ *right_limb);
            *left_limb ^= delta;
            *right_limb ^= delta;
        }
    }
}

impl FieldProduct for [u32; LIMB_COUNT] {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn multiply_limbs(&self, right: &Self) -> Self {
        multiply_limbs_inner(self, right)
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn square_limbs(&self) -> Self {
        square_limbs_inner(self)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn double_limbs(&self) -> Self {
        self.map(|limb| limb << 1_u32)
    }
}

/// Runs one weak carry pass over `limbs` in place.
fn weak_carry_in_place_inner(limbs: &mut [u32; LIMB_COUNT]) {
    let (weak_pairs, _) = limbs.as_chunks_mut::<2>();
    let mut carry: u32 = 0;
    for [even, odd] in weak_pairs {
        let even_sum = even.wrapping_add(carry);
        *even = even_sum & MASK26;
        let odd_sum = odd.wrapping_add(even_sum >> EVEN_BITS);
        *odd = odd_sum & MASK25;
        carry = odd_sum >> ODD_BITS;
    }
    let [first, second, ..] = limbs;
    let folded = first.wrapping_add(carry.wrapping_mul(TOP_CARRY_FACTOR));
    *first = folded & MASK26;
    *second = second.wrapping_add(folded >> EVEN_BITS);
}

/// Reduces `limbs` in place to its unique canonical value below `p`.
fn reduce_in_place(limbs: &mut [u32; LIMB_COUNT]) {
    weak_carry_in_place_inner(limbs);
    let (quotient_pairs, _) = limbs.as_chunks::<2>();
    let mut quotient = TOP_CARRY_FACTOR;
    for [even, odd] in quotient_pairs {
        quotient = even.wrapping_add(quotient) >> EVEN_BITS;
        quotient = odd.wrapping_add(quotient) >> ODD_BITS;
    }
    let (final_pairs, _) = limbs.as_chunks_mut::<2>();
    let mut final_carry = quotient.wrapping_mul(TOP_CARRY_FACTOR);
    for [even, odd] in final_pairs {
        let even_sum = even.wrapping_add(final_carry);
        *even = even_sum & MASK26;
        let odd_sum = odd.wrapping_add(even_sum >> EVEN_BITS);
        *odd = odd_sum & MASK25;
        final_carry = odd_sum >> ODD_BITS;
    }
}

/// Accumulates `N` 32x32-bit products into `initial` (`UMLAL` on Cortex-M33).
fn accumulate_column<const N: usize>(initial: u64, terms: &[(u32, u32); N]) -> u64 {
    let mut total = initial;
    for &(left, right) in terms {
        total = total.wrapping_add(u64::from(left).wrapping_mul(u64::from(right)));
    }
    total
}

/// Accumulates an even (26-bit) column and returns `(low_limb, carry)`.
fn even_column<const N: usize>(initial: u64, terms: &[(u32, u32); N]) -> (u32, u64) {
    let total = accumulate_column(initial, terms);
    (cast::truncate_u64_to_u32(total) & MASK26, total >> EVEN_BITS)
}

/// Accumulates an odd (25-bit) column and returns `(low_limb, carry)`.
fn odd_column<const N: usize>(initial: u64, terms: &[(u32, u32); N]) -> (u32, u64) {
    let total = accumulate_column(initial, terms);
    (cast::truncate_u64_to_u32(total) & MASK25, total >> ODD_BITS)
}

/// Folds the top carry out of limb 9 back into limb 0 and carries into limb 1.
fn finish_columns(
    carry9: u64,
    mut r0: u32,
    mut r1: u32,
    rest: &[u32; LIMB_COUNT - 2],
) -> [u32; LIMB_COUNT] {
    let folded = u64::from(r0).wrapping_add(carry9.wrapping_mul(TOP_CARRY_FACTOR_WIDE));
    r0 = cast::truncate_u64_to_u32(folded) & MASK26;
    r1 = r1.wrapping_add(cast::truncate_u64_to_u32(folded >> EVEN_BITS));
    let [r2, r3, r4, r5, r6, r7, r8, r9] = *rest;
    [r0, r1, r2, r3, r4, r5, r6, r7, r8, r9]
}

/// Columns 0..3 of the radix-2^25.5 product.
fn multiply_cols_0_3(
    left: &[u32; LIMB_COUNT],
    right: &[u32; LIMB_COUNT],
    right_19: &[u32; LIMB_COUNT - 1],
) -> ([u32; QUAD_COLS], u64) {
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9] = *left;
    let [b0, b1, b2, b3, ..] = *right;
    let [b1_19, b2_19, b3_19, b4_19, b5_19, b6_19, b7_19, b8_19, b9_19] = *right_19;
    let (r0, c0) = even_column(
        0,
        &[
            (a0, b0),
            (a1 << 1_u32, b9_19),
            (a2, b8_19),
            (a3 << 1_u32, b7_19),
            (a4, b6_19),
            (a5 << 1_u32, b5_19),
            (a6, b4_19),
            (a7 << 1_u32, b3_19),
            (a8, b2_19),
            (a9 << 1_u32, b1_19),
        ],
    );
    let (r1, c1) = odd_column(
        c0,
        &[
            (a0, b1),
            (a1, b0),
            (a2, b9_19),
            (a3, b8_19),
            (a4, b7_19),
            (a5, b6_19),
            (a6, b5_19),
            (a7, b4_19),
            (a8, b3_19),
            (a9, b2_19),
        ],
    );
    let (r2, c2) = even_column(
        c1,
        &[
            (a0, b2),
            (a1 << 1_u32, b1),
            (a2, b0),
            (a3 << 1_u32, b9_19),
            (a4, b8_19),
            (a5 << 1_u32, b7_19),
            (a6, b6_19),
            (a7 << 1_u32, b5_19),
            (a8, b4_19),
            (a9 << 1_u32, b3_19),
        ],
    );
    let (r3, c3) = odd_column(
        c2,
        &[
            (a0, b3),
            (a1, b2),
            (a2, b1),
            (a3, b0),
            (a4, b9_19),
            (a5, b8_19),
            (a6, b7_19),
            (a7, b6_19),
            (a8, b5_19),
            (a9, b4_19),
        ],
    );
    ([r0, r1, r2, r3], c3)
}

/// Columns 4..7 of the radix-2^25.5 product.
fn multiply_cols_4_7(
    left: &[u32; LIMB_COUNT],
    right: &[u32; LIMB_COUNT],
    right_19: &[u32; LIMB_COUNT - 1],
    carry3: u64,
) -> ([u32; QUAD_COLS], u64) {
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9] = *left;
    let [b0, b1, b2, b3, b4, b5, b6, b7, ..] = *right;
    let [_, _, _, _, b5_19, b6_19, b7_19, b8_19, b9_19] = *right_19;
    let (r4, c4) = even_column(
        carry3,
        &[
            (a0, b4),
            (a1 << 1_u32, b3),
            (a2, b2),
            (a3 << 1_u32, b1),
            (a4, b0),
            (a5 << 1_u32, b9_19),
            (a6, b8_19),
            (a7 << 1_u32, b7_19),
            (a8, b6_19),
            (a9 << 1_u32, b5_19),
        ],
    );
    let (r5, c5) = odd_column(
        c4,
        &[
            (a0, b5),
            (a1, b4),
            (a2, b3),
            (a3, b2),
            (a4, b1),
            (a5, b0),
            (a6, b9_19),
            (a7, b8_19),
            (a8, b7_19),
            (a9, b6_19),
        ],
    );
    let (r6, c6) = even_column(
        c5,
        &[
            (a0, b6),
            (a1 << 1_u32, b5),
            (a2, b4),
            (a3 << 1_u32, b3),
            (a4, b2),
            (a5 << 1_u32, b1),
            (a6, b0),
            (a7 << 1_u32, b9_19),
            (a8, b8_19),
            (a9 << 1_u32, b7_19),
        ],
    );
    let (r7, c7) = odd_column(
        c6,
        &[
            (a0, b7),
            (a1, b6),
            (a2, b5),
            (a3, b4),
            (a4, b3),
            (a5, b2),
            (a6, b1),
            (a7, b0),
            (a8, b9_19),
            (a9, b8_19),
        ],
    );
    ([r4, r5, r6, r7], c7)
}

/// Returns the product of `left` and `right` in radix-2^25.5, computing one column at a time
/// so only one 64-bit accumulator stays live on 32-bit cores.
fn multiply_limbs_inner(left: &[u32; LIMB_COUNT], right: &[u32; LIMB_COUNT]) -> [u32; LIMB_COUNT] {
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9] = *left;
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9] = *right;
    let b_19 = Zeroizing::new([
        b1.wrapping_mul(TOP_CARRY_FACTOR),
        b2.wrapping_mul(TOP_CARRY_FACTOR),
        b3.wrapping_mul(TOP_CARRY_FACTOR),
        b4.wrapping_mul(TOP_CARRY_FACTOR),
        b5.wrapping_mul(TOP_CARRY_FACTOR),
        b6.wrapping_mul(TOP_CARRY_FACTOR),
        b7.wrapping_mul(TOP_CARRY_FACTOR),
        b8.wrapping_mul(TOP_CARRY_FACTOR),
        b9.wrapping_mul(TOP_CARRY_FACTOR),
    ]);
    let [.., b9_19] = *b_19;
    let ([r0, r1, r2, r3], c3) = multiply_cols_0_3(left, right, &b_19);
    let ([r4, r5, r6, r7], c7) = multiply_cols_4_7(left, right, &b_19, c3);
    let (r8, c8) = even_column(
        c7,
        &[
            (a0, b8),
            (a1 << 1_u32, b7),
            (a2, b6),
            (a3 << 1_u32, b5),
            (a4, b4),
            (a5 << 1_u32, b3),
            (a6, b2),
            (a7 << 1_u32, b1),
            (a8, b0),
            (a9 << 1_u32, b9_19),
        ],
    );
    let (r9, c9) = odd_column(
        c8,
        &[
            (a0, b9),
            (a1, b8),
            (a2, b7),
            (a3, b6),
            (a4, b5),
            (a5, b4),
            (a6, b3),
            (a7, b2),
            (a8, b1),
            (a9, b0),
        ],
    );
    finish_columns(c9, r0, r1, &[r2, r3, r4, r5, r6, r7, r8, r9])
}

/// Columns 0..4 of the radix-2^25.5 square.
fn square_cols_0_4(
    limbs: &[u32; LIMB_COUNT],
    scaled_19: &[u32; HALF_COLS],
) -> ([u32; HALF_COLS], u64) {
    let [a0, a1, a2, a3, a4, a5, a6, a7, ..] = *limbs;
    let [a5_19, a6_19, a7_19, a8_19, a9_19] = *scaled_19;
    let (r0, c0) = even_column(
        0,
        &[
            (a0, a0),
            (a1 << 2_u32, a9_19),
            (a2 << 1_u32, a8_19),
            (a3 << 2_u32, a7_19),
            (a4 << 1_u32, a6_19),
            (a5 << 1_u32, a5_19),
        ],
    );
    let (r1, c1) = odd_column(
        c0,
        &[
            (a0 << 1_u32, a1),
            (a2 << 1_u32, a9_19),
            (a3 << 1_u32, a8_19),
            (a4 << 1_u32, a7_19),
            (a5 << 1_u32, a6_19),
        ],
    );
    let (r2, c2) = even_column(
        c1,
        &[
            (a0 << 1_u32, a2),
            (a1 << 1_u32, a1),
            (a3 << 2_u32, a9_19),
            (a4 << 1_u32, a8_19),
            (a5 << 2_u32, a7_19),
            (a6, a6_19),
        ],
    );
    let (r3, c3) = odd_column(
        c2,
        &[
            (a0 << 1_u32, a3),
            (a1 << 1_u32, a2),
            (a4 << 1_u32, a9_19),
            (a5 << 1_u32, a8_19),
            (a6 << 1_u32, a7_19),
        ],
    );
    let (r4, c4) = even_column(
        c3,
        &[
            (a0 << 1_u32, a4),
            (a1 << 2_u32, a3),
            (a2, a2),
            (a5 << 2_u32, a9_19),
            (a6 << 1_u32, a8_19),
            (a7 << 1_u32, a7_19),
        ],
    );
    ([r0, r1, r2, r3, r4], c4)
}

/// Returns the square of `limbs` in radix-2^25.5 (55 products), computing one column at a time.
fn square_limbs_inner(limbs: &[u32; LIMB_COUNT]) -> [u32; LIMB_COUNT] {
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9] = *limbs;
    let scaled_19 = Zeroizing::new([
        a5.wrapping_mul(TOP_CARRY_FACTOR),
        a6.wrapping_mul(TOP_CARRY_FACTOR),
        a7.wrapping_mul(TOP_CARRY_FACTOR),
        a8.wrapping_mul(TOP_CARRY_FACTOR),
        a9.wrapping_mul(TOP_CARRY_FACTOR),
    ]);
    let [_, _, _, a8_19, a9_19] = *scaled_19;
    let ([r0, r1, r2, r3, r4], c4) = square_cols_0_4(limbs, &scaled_19);
    let (r5, c5) = odd_column(
        c4,
        &[
            (a0 << 1_u32, a5),
            (a1 << 1_u32, a4),
            (a2 << 1_u32, a3),
            (a6 << 1_u32, a9_19),
            (a7 << 1_u32, a8_19),
        ],
    );
    let (r6, c6) = even_column(
        c5,
        &[
            (a0 << 1_u32, a6),
            (a1 << 2_u32, a5),
            (a2 << 1_u32, a4),
            (a3 << 1_u32, a3),
            (a7 << 2_u32, a9_19),
            (a8, a8_19),
        ],
    );
    let (r7, c7) = odd_column(
        c6,
        &[
            (a0 << 1_u32, a7),
            (a1 << 1_u32, a6),
            (a2 << 1_u32, a5),
            (a3 << 1_u32, a4),
            (a8 << 1_u32, a9_19),
        ],
    );
    let (r8, c8) = even_column(
        c7,
        &[
            (a0 << 1_u32, a8),
            (a1 << 2_u32, a7),
            (a2 << 1_u32, a6),
            (a3 << 2_u32, a5),
            (a4, a4),
            (a9 << 1_u32, a9_19),
        ],
    );
    let (r9, c9) = odd_column(
        c8,
        &[
            (a0 << 1_u32, a9),
            (a1 << 1_u32, a8),
            (a2 << 1_u32, a7),
            (a3 << 1_u32, a6),
            (a4 << 1_u32, a5),
        ],
    );
    finish_columns(c9, r0, r1, &[r2, r3, r4, r5, r6, r7, r8, r9])
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;
    use crate::curve25519::field::FieldElement;

    /// Squares 32-bit limbs `count` times.
    fn sq_n(value: &[u32; LIMB_COUNT], count: u32) -> [u32; LIMB_COUNT] {
        let mut current = *value;
        for _ in 0..count {
            current = current.square_limbs();
        }
        current
    }

    /// Computes `element^((p - 5) / 8)` on 32-bit limbs with the same addition chain as `pow_p58`.
    fn pow_p58_32(element: &[u32; LIMB_COUNT]) -> [u32; LIMB_COUNT] {
        let mut run10 = element.square_limbs();
        run10 = element.multiply_limbs(&run10);
        let mut odd_run = sq_n(&run10, 2);
        odd_run = run10.multiply_limbs(&odd_run);
        odd_run = odd_run.square_limbs();
        odd_run = odd_run.multiply_limbs(element);
        run10 = sq_n(&odd_run, 5);
        run10 = run10.multiply_limbs(&odd_run);
        let mut even_run = sq_n(&run10, 5);
        even_run = even_run.multiply_limbs(&odd_run);
        odd_run = sq_n(&even_run, 15);
        odd_run = odd_run.multiply_limbs(&even_run);
        even_run = sq_n(&odd_run, 30);
        even_run = even_run.multiply_limbs(&odd_run);
        odd_run = sq_n(&even_run, 60);
        odd_run = odd_run.multiply_limbs(&even_run);
        even_run = sq_n(&odd_run, 120);
        even_run = even_run.multiply_limbs(&odd_run);
        even_run = sq_n(&even_run, 10);
        even_run = even_run.multiply_limbs(&run10);
        even_run = sq_n(&even_run, 2);
        even_run.multiply_limbs(element)
    }

    /// Draws random 32-byte input.
    fn draw_bytes(random: &mut SplitMix64) -> [u8; field::ENCODED_BYTES] {
        let mut bytes = [0_u8; field::ENCODED_BYTES];
        let (chunks, _) = bytes.as_chunks_mut::<8>();
        for chunk in chunks {
            *chunk = random.draw().to_le_bytes();
        }
        bytes
    }

    #[test]
    fn limbs32_agrees_with_limbs64_on_edges() {
        let mut p_minus_1 = [0xFF_u8; field::ENCODED_BYTES];
        p_minus_1[0] = 0xEC;
        p_minus_1[31] = 0x7F;
        let mut p_bytes = [0xFF_u8; field::ENCODED_BYTES];
        p_bytes[0] = 0xED;
        p_bytes[31] = 0x7F;
        let mut one = [0_u8; field::ENCODED_BYTES];
        one[0] = 1;
        let mut top_bit = [0_u8; field::ENCODED_BYTES];
        top_bit[31] = 0x80;
        let edges = [
            [0_u8; field::ENCODED_BYTES],
            one,
            [0xFF_u8; field::ENCODED_BYTES],
            p_minus_1,
            p_bytes,
            top_bit,
        ];

        for left_bytes in &edges {
            let a64 = <[u64; field::RADIX51_LIMB_COUNT]>::from_bytes(left_bytes);
            let a32 = <[u32; LIMB_COUNT]>::from_bytes(left_bytes);
            assert_eq!(a32.encode(), a64.encode());
            let mut weak32 = a32;
            weak32.weak_carry_in_place();
            assert_eq!(weak32.encode(), a64.encode());
            assert_eq!(from_radix51(&a64).encode(), a64.encode());
            assert_eq!(a32.is_zero(), a64.is_zero());
            assert_eq!(a32.neg().encode(), a64.neg().encode());
            assert_eq!(a32.square_limbs().encode(), a64.square_limbs().encode());
            assert_eq!(
                a32.square_limbs().double_limbs().encode(),
                a64.square_limbs().double_limbs().encode(),
            );
            assert_eq!(
                pow_p58_32(&a32).encode(),
                FieldElement::from_bytes(left_bytes).pow_p58().encode(),
            );
            for right_bytes in &edges {
                let b64 = <[u64; field::RADIX51_LIMB_COUNT]>::from_bytes(right_bytes);
                let b32 = <[u32; LIMB_COUNT]>::from_bytes(right_bytes);
                let mut sum64 = [0_u64; field::RADIX51_LIMB_COUNT];
                let mut sum32 = [0_u32; LIMB_COUNT];
                a64.add_into(&b64, &mut sum64);
                a32.add_into(&b32, &mut sum32);
                assert_eq!(sum32.encode(), sum64.encode());

                let mut diff64 = [0_u64; field::RADIX51_LIMB_COUNT];
                let mut diff32 = [0_u32; LIMB_COUNT];
                a64.sub_into(&b64, &mut diff64);
                a32.sub_into(&b32, &mut diff32);
                assert_eq!(diff32.encode(), diff64.encode());

                assert_eq!(a32.multiply_limbs(&b32).encode(), a64.multiply_limbs(&b64).encode());

                for bit in [0_u8, 1] {
                    let choice = Choice::from_low_bit(bit);
                    let mut target32 = a32;
                    let mut target64 = a64;
                    b32.conditional_assign_masked(b32.mask_of(choice), &mut target32);
                    b64.conditional_assign_masked(b64.mask_of(choice), &mut target64);
                    assert_eq!(target32.encode(), target64.encode());

                    let mut swap_l32 = a32;
                    let mut swap_r32 = b32;
                    let mut swap_l64 = a64;
                    let mut swap_r64 = b64;
                    swap_l32.conditional_swap(&mut swap_r32, choice);
                    swap_l64.conditional_swap(&mut swap_r64, choice);
                    assert_eq!(swap_l32.encode(), swap_l64.encode());
                    assert_eq!(swap_r32.encode(), swap_r64.encode());
                }
            }
        }
    }

    #[test]
    fn limbs32_agrees_with_limbs64_on_ten_thousand_draws() {
        let mut random = SplitMix64::new(0x3235_3531_3946_3141);
        for index in 0_u32..10_000 {
            let left_bytes = draw_bytes(&mut random);
            let right_bytes = draw_bytes(&mut random);
            let a64 = <[u64; field::RADIX51_LIMB_COUNT]>::from_bytes(&left_bytes);
            let b64 = <[u64; field::RADIX51_LIMB_COUNT]>::from_bytes(&right_bytes);
            let a32 = <[u32; LIMB_COUNT]>::from_bytes(&left_bytes);
            let b32 = <[u32; LIMB_COUNT]>::from_bytes(&right_bytes);

            assert_eq!(a32.encode(), a64.encode());
            assert_eq!(from_radix51(&a64).encode(), a64.encode());

            let mut sum64 = [0_u64; field::RADIX51_LIMB_COUNT];
            let mut sum32 = [0_u32; LIMB_COUNT];
            a64.add_into(&b64, &mut sum64);
            a32.add_into(&b32, &mut sum32);
            let mut sum3_64 = [0_u64; field::RADIX51_LIMB_COUNT];
            let mut sum3_32 = [0_u32; LIMB_COUNT];
            sum64.add_into(&a64, &mut sum3_64);
            sum32.add_into(&a32, &mut sum3_32);
            assert_eq!(sum3_32.encode(), sum3_64.encode());
            let mut weak32 = sum3_32;
            weak32.weak_carry_in_place();
            assert_eq!(weak32.encode(), sum3_64.encode());

            let mut diff64 = [0_u64; field::RADIX51_LIMB_COUNT];
            let mut diff32 = [0_u32; LIMB_COUNT];
            sum3_64.sub_into(&sum64, &mut diff64);
            sum3_32.sub_into(&sum32, &mut diff32);
            assert_eq!(diff32.encode(), diff64.encode());

            assert_eq!(sum3_32.neg().encode(), sum3_64.neg().encode());
            assert_eq!(
                sum3_32.multiply_limbs(&sum32).encode(),
                sum3_64.multiply_limbs(&sum64).encode(),
            );
            assert_eq!(sum3_32.square_limbs().encode(), sum3_64.square_limbs().encode());
            if index < 256 {
                assert_eq!(
                    pow_p58_32(&a32).encode(),
                    FieldElement::from_bytes(&left_bytes).pow_p58().encode(),
                );
            }
        }
    }

    #[test]
    fn chained_weak_carry_additions_stay_bounded_on_32_bit_limbs() {
        let mut p_minus_1 = [0xFF_u8; field::ENCODED_BYTES];
        p_minus_1[0] = 0xEC;
        p_minus_1[31] = 0x7F;
        for seed_bytes in [p_minus_1, [0xFF_u8; field::ENCODED_BYTES]] {
            let base32 = <[u32; LIMB_COUNT]>::from_bytes(&seed_bytes);
            let base64 = <[u64; field::RADIX51_LIMB_COUNT]>::from_bytes(&seed_bytes);
            let mut sum32 = base32;
            let mut sum64 = base64;
            for _ in 0..8_u32 {
                let mut next32 = [0_u32; LIMB_COUNT];
                sum32.add_into(&base32, &mut next32);
                FieldLinear::weak_carry_in_place(&mut next32);
                sum32 = next32;

                let mut next64 = [0_u64; field::RADIX51_LIMB_COUNT];
                sum64.add_into(&base64, &mut next64);
                FieldLinear::weak_carry_in_place(&mut next64);
                sum64 = next64;
            }
            assert_eq!(sum32.encode(), sum64.encode());
            assert_eq!(
                sum32.multiply_limbs(&sum32).encode(),
                sum64.multiply_limbs(&sum64).encode()
            );
            assert_eq!(sum32.square_limbs().encode(), sum64.square_limbs().encode());
            let mut diff32 = [0_u32; LIMB_COUNT];
            let mut diff64 = [0_u64; field::RADIX51_LIMB_COUNT];
            base32.sub_into(&sum32, &mut diff32);
            base64.sub_into(&sum64, &mut diff64);
            assert_eq!(diff32.encode(), diff64.encode());
            assert_eq!(sum32.neg().encode(), sum64.neg().encode());
        }
    }
}
