//! The field operations, for a caller that holds the data-independent timing
//! mode.
//!
//! Every temporary that holds a value derived from an operand is wiped
//! before the operation returns.

use bittensor_timing::Choice;
use zeroize::Zeroizing;

use crate::curve25519::field::{
    self, FieldCodec, FieldElement, FieldLinear as _, FieldProduct as _, FieldScratch,
    FieldSelect as _,
};

/// The bits of the top byte of an encoding that hold the value; the eighth
/// is outside the field.
const TOP_BYTE_VALUE_MASK: u8 = 0x7F;

/// The largest lowest byte of a canonical encoding whose other value bits
/// are all set: the lowest byte of p - 1.
const MAX_CANONICAL_LOW_BYTE: u8 = 0xEC;

/// Shifts the top bit of a byte down to bit 0.
const TOP_BIT_SHIFT: u32 = u8::BITS - 1;

/// Squarings of the addition chain in [`pow_p58`]: 2.
const SQUARINGS2: u32 = 2;

/// Squarings of the addition chain in [`pow_p58`]: 5.
const SQUARINGS5: u32 = 5;

/// Squarings of the addition chain in [`pow_p58`]: 10.
const SQUARINGS10: u32 = 10;

/// Squarings of the addition chain in [`pow_p58`]: 15.
const SQUARINGS15: u32 = 15;

/// Squarings of the addition chain in [`pow_p58`]: 30.
const SQUARINGS30: u32 = 30;

/// Squarings of the addition chain in [`pow_p58`]: 60.
const SQUARINGS60: u32 = 60;

/// Squarings of the addition chain in [`pow_p58`]: 120.
const SQUARINGS120: u32 = 120;

/// Field elements that [`pow_p58`] keeps.
const POW_P58_TEMPORARIES: usize = 3;

/// Returns the value of the low 255 bits of `bytes`, little-endian.
pub(crate) fn from_bytes(bytes: &[u8; field::ENCODED_BYTES]) -> FieldElement {
    FieldElement { limbs: FieldCodec::from_bytes(bytes) }
}

/// Returns the canonical encoding of `element`.
pub(crate) fn encode(element: &FieldElement) -> [u8; field::ENCODED_BYTES] {
    element.limbs.encode()
}

/// Returns whether `bytes` is the canonical encoding of an element: the top
/// bit clear and the value below p.
pub(crate) fn is_canonical(bytes: &[u8; field::ENCODED_BYTES]) -> bool {
    let [first, middle @ .., last] = *bytes;
    let mut not_all_ones = u16::from((last & TOP_BYTE_VALUE_MASK) ^ TOP_BYTE_VALUE_MASK);
    for byte in middle {
        not_all_ones |= u16::from(byte ^ u8::MAX);
    }
    let high_all_ones = not_all_ones.wrapping_sub(1) >> u8::BITS;
    let low_at_least_p =
        u16::from(MAX_CANONICAL_LOW_BYTE).wrapping_sub(u16::from(first)) >> u8::BITS;
    let top_bit = u16::from(last >> TOP_BIT_SHIFT);
    let [rejected, _] = ((high_all_ones & low_at_least_p) | top_bit).to_le_bytes();
    bittensor_timing::opaque_predicate(rejected ^ 1)
}

/// Returns whether `element` is zero, whatever form its limbs hold.
pub(crate) fn is_zero(element: &FieldElement) -> bool {
    element.limbs.is_zero()
}

/// Returns whether `left` and `right` hold one value modulo p.
pub(crate) fn is_equivalent(left: &FieldElement, right: &FieldElement) -> bool {
    let difference = Zeroizing::new(sub(left, right));
    is_zero(&difference)
}

/// Returns whether the canonical encoding of `element` is odd.
pub(crate) fn is_negative(element: &FieldElement) -> bool {
    let bytes = Zeroizing::new(encode(element));
    let [first, ..] = *bytes;
    opaque_predicate(first & 1)
}

/// Returns whether the low bit of `bit` is set, read after the timing
/// barrier so that the optimizer cannot branch on the comparison that produced it.
pub(crate) fn opaque_predicate(bit: u8) -> bool {
    bittensor_timing::opaque_predicate(bit)
}

/// Writes the limb-wise sum of `left` and `right` into `output`.
pub(crate) fn add_into(left: &FieldElement, right: &FieldElement, output: &mut FieldElement) {
    left.limbs.add_into(&right.limbs, &mut output.limbs);
}

/// Returns the limb-wise sum of `left` and `right` for inlining inside point
/// formulas.
pub(crate) fn add_inner(left: &FieldElement, right: &FieldElement) -> FieldElement {
    let mut output = FieldElement::ZERO;
    add_into(left, right, &mut output);
    output
}

/// Returns the limb-wise sum of `left` and `right`.
// reason: barrier keeping cold callers to 1 out-of-line 40-byte copy; hot point formulas use
// `add_into` and `add_inner`.
#[inline(never)]
pub(crate) fn add(left: &FieldElement, right: &FieldElement) -> FieldElement {
    add_inner(left, right)
}

/// Writes `left - right` through a bias multiple of `p` and a streaming weak reduction into
/// `output`.
pub(crate) fn sub_into(left: &FieldElement, right: &FieldElement, output: &mut FieldElement) {
    left.limbs.sub_into(&right.limbs, &mut output.limbs);
}

/// Returns `left - right` through a bias multiple of `p` and a weak reduction for
/// inlining inside point formulas.
pub(crate) fn sub_inner(left: &FieldElement, right: &FieldElement) -> FieldElement {
    let mut output = FieldElement::ZERO;
    sub_into(left, right, &mut output);
    output
}

/// Returns `left - right` through a bias multiple of `p` and a weak reduction.
// reason: barrier keeping cold callers to 1 out-of-line 40-byte copy; hot point formulas use
// `sub_into` and `sub_inner`.
#[inline(never)]
pub(crate) fn sub(left: &FieldElement, right: &FieldElement) -> FieldElement {
    sub_inner(left, right)
}

/// Returns `-element` against the bias that [`sub`] uses.
pub(crate) fn neg(element: &FieldElement) -> FieldElement {
    FieldElement { limbs: element.limbs.neg() }
}

/// Returns `element` or its negation, whichever has an even canonical
/// encoding.
pub(crate) fn abs(element: &FieldElement) -> FieldElement {
    let negative = Zeroizing::new(neg(element));
    let sign = Choice::from_low_bit(u8::from(is_negative(element)));
    FieldElement { limbs: bittensor_timing::select(negative.limbs, element.limbs, sign) }
}

/// Replaces `target` by `source` when `choice` is 1, without a branch or an
/// address that depends on `choice`.
pub(crate) fn conditional_assign(source: &FieldElement, choice: Choice, target: &mut FieldElement) {
    let mask = source.limbs.mask_of(choice);
    source.limbs.conditional_assign_masked(mask, &mut target.limbs);
}

/// Replaces each element of `target` by the matching element of `source` when `choice` is 1,
/// with one timing barrier for the whole slice.
pub(crate) fn conditional_assign_slice<const N: usize>(
    source: &[FieldElement; N],
    choice: Choice,
    target: &mut [FieldElement; N],
) {
    let Some(first) = source.first() else { return };
    let mask = first.limbs.mask_of(choice);
    // reason: both arrays hold `N` elements by their types.
    for (target_field, source_field) in target.iter_mut().zip(source) {
        source_field.limbs.conditional_assign_masked(mask, &mut target_field.limbs);
    }
}

/// Swaps `left` and `right` when `choice` is 1, without a branch or an address
/// that depends on `choice`.
pub(crate) fn conditional_swap(left: &mut FieldElement, right: &mut FieldElement, choice: Choice) {
    left.limbs.conditional_swap(&mut right.limbs, choice);
}

/// Returns the product of `left` and `right` through the active limb backend.
pub(crate) fn mul(left: &FieldElement, right: &FieldElement) -> FieldElement {
    FieldElement { limbs: left.limbs.multiply_limbs(&right.limbs) }
}

/// Returns the square of `element` through the active limb backend.
pub(crate) fn square(element: &FieldElement) -> FieldElement {
    FieldElement { limbs: element.limbs.square_limbs() }
}

/// Returns twice the square of `element`, in loose form.
pub(crate) fn square_double(element: &FieldElement) -> FieldElement {
    let squared = square(element);
    FieldElement { limbs: squared.limbs.double_limbs() }
}

/// Returns `element` squared `count` times; `count` is at least one.
// reason: keeps the squarings a loop; inlined, each chain unrolls every squaring into a call.
// The Cortex-M33 `keys` signing closure measured 48,952 bytes of .text with it and 50,508
// without.
#[inline(never)]
fn square_repeated(element: &FieldElement, count: u32) -> FieldElement {
    let mut output = square(element);
    for _ in 1..count {
        output = square(&output);
    }
    output
}

/// Returns the multiplicative inverse of `element` modulo `p = 2^255 - 19`, or zero for zero,
/// via constant-time Bernstein-Yang `safegcd`.
pub(crate) fn invert(element: &FieldElement) -> FieldElement {
    let words = Zeroizing::new(element.limbs.to_canonical_words());
    let inverted = Zeroizing::new(crate::safegcd::invert(&words, &crate::safegcd::CURVE25519_P));
    FieldElement { limbs: FieldCodec::from_canonical_words(&inverted) }
}

/// Returns `element^((p - 5) / 8) = element^(2^252 - 3)`, by the addition
/// chain of ref10. A name `runN` in a comment is `element^(2^N - 1)`.
pub(crate) fn pow_p58(element: &FieldElement) -> FieldElement {
    // Three wiped slots, each reused once the chain has spent its power.
    let mut scratch = Zeroizing::new(FieldScratch::<POW_P58_TEMPORARIES>::ZERO);
    let [run10, odd_run, even_run] = scratch.elements_mut();
    *run10 = square(element);
    *run10 = mul(element, run10);
    *odd_run = square_repeated(run10, SQUARINGS2);
    *odd_run = mul(run10, odd_run);
    *odd_run = square(odd_run);
    // run5
    *odd_run = mul(odd_run, element);
    *run10 = square_repeated(odd_run, SQUARINGS5);
    *run10 = mul(run10, odd_run);
    *even_run = square_repeated(run10, SQUARINGS5);
    // run15
    *even_run = mul(even_run, odd_run);
    *odd_run = square_repeated(even_run, SQUARINGS15);
    // run30
    *odd_run = mul(odd_run, even_run);
    *even_run = square_repeated(odd_run, SQUARINGS30);
    // run60
    *even_run = mul(even_run, odd_run);
    *odd_run = square_repeated(even_run, SQUARINGS60);
    // run120
    *odd_run = mul(odd_run, even_run);
    *even_run = square_repeated(odd_run, SQUARINGS120);
    // run240
    *even_run = mul(even_run, odd_run);
    *even_run = square_repeated(even_run, SQUARINGS10);
    // run250
    *even_run = mul(even_run, run10);
    *even_run = square_repeated(even_run, SQUARINGS2);
    mul(even_run, element)
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;

    /// Returns `element` after one weak carry pass.
    fn weak_reduce(element: &FieldElement) -> FieldElement {
        FieldElement { limbs: field::limbs64::weak_reduce_limbs(&element.limbs) }
    }

    /// Returns an element with each limb drawn below 2^54, the loose bound
    /// of the product's operands.
    fn draw_loose(random: &mut SplitMix64) -> FieldElement {
        let mut limbs = [0_u64; field::RADIX51_LIMB_COUNT];
        for limb in &mut limbs {
            *limb = random.draw() >> 10_u32;
        }
        FieldElement { limbs }
    }

    #[test]
    fn field_boundary_encodings_hold_zero_and_one() {
        let mut one_bytes = [0_u8; 32];
        one_bytes[0] = 1;
        assert_eq!(encode(&FieldElement::ZERO), [0_u8; 32]);
        assert_eq!(encode(&FieldElement::ONE), one_bytes);
        let mut selected = FieldElement::ZERO;
        conditional_assign(&FieldElement::ONE, Choice::from_low_bit(0), &mut selected);
        assert!(is_equivalent(&selected, &FieldElement::ZERO));
        conditional_assign(&FieldElement::ONE, Choice::from_low_bit(1), &mut selected);
        assert!(is_equivalent(&selected, &FieldElement::ONE));
    }

    #[test]
    fn a_carry_out_of_each_limb_is_the_next_limb_or_nineteen() {
        for index in 0..5 {
            let mut actual = FieldElement::ZERO;
            actual.limbs[index] = 1 << 51_u32;
            let mut expected = FieldElement::ZERO;
            if index == 4 {
                expected.limbs[0] = 19;
            } else {
                expected.limbs[index + 1] = 1;
            }
            assert!(is_equivalent(&actual, &expected), "limb {index}");
        }
    }

    #[test]
    fn twice_d_is_d_plus_d_weakly_reduced() {
        let doubled = weak_reduce(&add(&FieldElement::EDWARDS_D, &FieldElement::EDWARDS_D));
        assert_eq!(doubled.limbs, FieldElement::EDWARDS_D2.limbs);
    }

    #[test]
    fn decode_rejects_the_top_bit_and_values_from_p() {
        let mut p_bytes = [0xFF_u8; 32];
        p_bytes[0] = 0xED;
        p_bytes[31] = 0x7F;
        assert!(FieldElement::decode(&p_bytes).is_none());
        let mut p_minus_one = p_bytes;
        p_minus_one[0] = 0xEC;
        let decoded = FieldElement::decode(&p_minus_one).map(|element| element.encode());
        assert_eq!(decoded, Some(p_minus_one));
        let mut top_bit = [0_u8; 32];
        top_bit[31] = 0x80;
        assert!(FieldElement::decode(&top_bit).is_none());
        assert_eq!(FieldElement::from_bytes(&top_bit).encode(), [0_u8; 32]);
    }

    #[test]
    fn every_low_byte_decides_canonicity_of_the_all_ones_encoding() {
        for low in 0..=u8::MAX {
            let mut bytes = [0xFF_u8; 32];
            bytes[0] = low;
            bytes[31] = 0x7F;
            assert_eq!(is_canonical(&bytes), low < 0xED, "low byte {low:#04X}");
        }
    }

    #[test]
    fn the_square_equals_the_product_with_itself() {
        let mut random = SplitMix64::new(0x5351_5541_5245_0001);
        for _ in 0_u32..10_000 {
            let element = draw_loose(&mut random);
            assert!(is_equivalent(&square(&element), &mul(&element, &element)));
            let twice = add(&square(&element), &square(&element));
            assert!(is_equivalent(&square_double(&element), &twice));
        }
    }

    #[test]
    fn abs_and_negation_agree_with_the_sign() {
        let mut random = SplitMix64::new(0x4142_5300_0000_0001);
        for _ in 0_u32..1_000 {
            let element = weak_reduce(&draw_loose(&mut random));
            let absolute = abs(&element);
            assert!(!is_negative(&absolute));
            let negated = neg(&element);
            assert!(is_equivalent(&absolute, &element) || is_equivalent(&absolute, &negated));
            assert!(is_zero(&add(&element, &negated)));
        }
    }

    #[test]
    fn chained_public_additions_feed_mul_square_sub_and_neg_safely() {
        let mut p_minus_1 = [0xFF_u8; 32];
        p_minus_1[0] = 0xEC;
        p_minus_1[31] = 0x7F;
        let base = FieldElement::decode(&p_minus_1).unwrap();
        let mut sum = base;
        for _ in 0..8_u32 {
            sum = sum.add(&base);
        }
        // `9 * (p - 1) == -9 (mod p)`.
        let mut nine_bytes = [0_u8; 32];
        nine_bytes[0] = 9;
        let nine = FieldElement::decode(&nine_bytes).unwrap();
        let neg_nine = nine.neg();
        assert_eq!(sum.encode(), neg_nine.encode());
        assert_eq!(sum.mul(&sum).encode(), nine.mul(&nine).encode());
        assert_eq!(sum.square().encode(), nine.square().encode());
        assert_eq!(FieldElement::ZERO.sub(&sum).encode(), nine.encode());
        assert_eq!(sum.neg().encode(), nine.encode());
    }
}
