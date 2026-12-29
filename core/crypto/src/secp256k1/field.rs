//! The field of integers modulo p = 2^256 - 2^32 - 977.
//!
//! On 64-bit targets an element uses five 52-bit `u64` limbs (top limb 48 bits, 40 bytes).
//! On 32-bit targets an element uses eight canonical 32-bit `u32` limbs (32 bytes) with
//! `u32::carrying_mul_add` (`UMAAL` on Cortex-M33).
//! Every function here runs in the timing mode of its caller, which holds it.

use bittensor_timing::Choice;
use zeroize::{Zeroize, Zeroizing};

mod limbs32;
mod limbs64;

/// Target-specific byte encoding and reduction for secp256k1 field limbs.
trait FieldCodec: Copy {
    /// Decodes a canonical 32-byte big-endian field element, or returns `None` when `value >= p`.
    fn decode(bytes: &[u8; ENCODED_BYTES]) -> Option<Self>;

    /// Encodes `self` canonically as 32 big-endian bytes.
    fn encode(&self) -> [u8; ENCODED_BYTES];

    /// Returns the canonical little-endian 256-bit value below `p` as four 64-bit words.
    fn to_words(&self) -> [u64; WORD_COUNT];

    /// Returns the canonical representative of `self` below `p`.
    fn reduce(&self) -> Self;
}

/// Target-specific predicates for secp256k1 field limbs.
trait FieldPredicate: Copy {
    /// Returns whether `self` represents zero modulo `p`.
    fn is_zero(&self) -> bool;

    /// Returns whether the canonical representative of `self` is odd.
    fn is_odd(&self) -> bool;
}

/// Target-specific equivalence and constant-time selection for secp256k1 field limbs.
trait FieldSelect: Copy {
    /// Returns whether `self` and `right` represent the same residue modulo `p`.
    fn is_equivalent(&self, right: &Self) -> bool;

    /// Replaces `target` by `self` when `choice` is 1, without branching.
    fn conditional_assign(&self, choice: Choice, target: &mut Self);
}

/// Target-specific field arithmetic for secp256k1 field limbs.
trait FieldArithmetic: Copy {
    /// Returns `self + right` modulo `p`.
    fn add(&self, right: &Self) -> Self;

    /// Returns `self - right` modulo `p`.
    fn sub(&self, right: &Self) -> Self;

    /// Returns `-self` modulo `p`.
    fn negate(&self) -> Self;

    /// Returns `self * right` modulo `p` in canonical form.
    fn mul(&self, right: &Self) -> Self;

    /// Returns `self * self` modulo `p` in canonical form.
    fn square(&self) -> Self;
}

/// Bytes of an encoded field element.
pub(crate) const ENCODED_BYTES: usize = 32;

/// Words of the 256-bit integer of an encoding.
const WORD_COUNT: usize = 4;

/// `p` in 64-bit words, least significant first.
const MODULUS_WORDS: [u64; WORD_COUNT] =
    [0xFFFF_FFFE_FFFF_FC2F, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF];

/// Temporary field elements held across the square-root addition chain.
const SQRT_TEMPORARIES: usize = 6;

/// Squarings between the multiplications of the square-root chain.
const SQUARINGS2: u32 = 2;
/// See [`SQUARINGS2`].
const SQUARINGS3: u32 = 3;
/// See [`SQUARINGS2`].
const SQUARINGS6: u32 = 6;
/// See [`SQUARINGS2`].
const SQUARINGS11: u32 = 11;
/// See [`SQUARINGS2`].
const SQUARINGS22: u32 = 22;
/// See [`SQUARINGS2`].
const SQUARINGS23: u32 = 23;
/// See [`SQUARINGS2`].
const SQUARINGS44: u32 = 44;
/// See [`SQUARINGS2`].
const SQUARINGS88: u32 = 88;

/// An element of the field of integers modulo `p`, in five 52-bit limbs.
#[cfg(not(target_pointer_width = "32"))]
#[derive(Debug, Clone, Copy)]
pub(crate) struct FieldElement {
    /// The value is the sum of limb `i` times `2^(52 i)`.
    limbs: [u64; limbs64::LIMB_COUNT],
}

/// An element of the field of integers modulo `p`, in eight canonical 32-bit limbs.
#[cfg(target_pointer_width = "32")]
#[derive(Debug, Clone, Copy)]
pub(crate) struct FieldElement {
    /// Canonical little-endian 32-bit limbs, always below `p`.
    limbs: [u32; limbs32::LIMB_COUNT],
}

const _: () = {
    let [first32, ..] = limbs32::from_words(&[1, 0, 0, 0]);
    let [first64, ..] = limbs64::from_words(&[1, 0, 0, 0]);
    assert!(first32 == 1 && first64 == 1, "both limb backends preserve the identity");
};

impl FieldElement {
    /// The multiplicative identity.
    pub(crate) const ONE: Self = from_words(&[1, 0, 0, 0]);
    /// The curve constant `b = 7` of `y^2 = x^3 + 7`.
    pub(crate) const SEVEN: Self = from_words(&[7, 0, 0, 0]);
    /// The additive identity.
    pub(crate) const ZERO: Self = from_words(&[0, 0, 0, 0]);
}

impl Zeroize for FieldElement {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    #[cfg(not(target_pointer_width = "32"))]
    fn zeroize(&mut self) {
        crate::wipe::u64s(&mut self.limbs);
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    #[cfg(target_pointer_width = "32")]
    fn zeroize(&mut self) {
        crate::wipe::u32s(&mut self.limbs);
    }
}

/// Returns the element of the 256-bit integer `words`, least significant word first.
#[cfg(target_pointer_width = "32")]
pub(crate) const fn from_words(words: &[u64; WORD_COUNT]) -> FieldElement {
    FieldElement { limbs: limbs32::from_words(words) }
}

/// Returns the element of the 256-bit integer `words`, least significant word first.
#[cfg(not(target_pointer_width = "32"))]
pub(crate) const fn from_words(words: &[u64; WORD_COUNT]) -> FieldElement {
    FieldElement { limbs: limbs64::from_words(words) }
}

/// Returns the element encoded big-endian by `bytes`, or `None` when the value is `p` or more.
pub(crate) fn decode(bytes: &[u8; ENCODED_BYTES]) -> Option<FieldElement> {
    FieldCodec::decode(bytes).map(|limbs| FieldElement { limbs })
}

/// Returns the canonical big-endian encoding of `element`.
pub(crate) fn encode(element: &FieldElement) -> [u8; ENCODED_BYTES] {
    element.limbs.encode()
}

/// Returns the sum of `left` and `right` modulo `p`.
pub(crate) fn add(left: &FieldElement, right: &FieldElement) -> FieldElement {
    FieldElement { limbs: left.limbs.add(&right.limbs) }
}

/// Returns `left - right` modulo `p`.
pub(crate) fn sub(left: &FieldElement, right: &FieldElement) -> FieldElement {
    FieldElement { limbs: left.limbs.sub(&right.limbs) }
}

/// Returns `-element` modulo `p`.
pub(crate) fn negate(element: &FieldElement) -> FieldElement {
    FieldElement { limbs: element.limbs.negate() }
}

/// Returns the canonical product.
pub(crate) fn mul(left: &FieldElement, right: &FieldElement) -> FieldElement {
    FieldElement { limbs: left.limbs.mul(&right.limbs) }
}

/// Returns the canonical square.
pub(crate) fn square(element: &FieldElement) -> FieldElement {
    FieldElement { limbs: element.limbs.square() }
}

/// Squares `element` `count` times in place.
fn square_repeated(count: u32, element: &mut FieldElement) {
    for _ in 0..count {
        *element = square(element);
    }
}

/// Squares `element` `count` times in place, then multiplies it by `factor`.
// reason: one copy for every step of the chains: inlined, the Cortex-M33 KAT link took 2,192
// more bytes of code.
#[inline(never)]
fn square_repeated_mul(count: u32, factor: &FieldElement, element: &mut FieldElement) {
    square_repeated(count, element);
    *element = mul(element, factor);
}

/// Returns the multiplicative inverse modulo `p`, or zero for zero, via constant-time
/// Bernstein-Yang `safegcd`.
// reason: barrier so the 256-bit safegcd inversion frame is released before callers proceed.
#[inline(never)]
pub(crate) fn invert(element: &FieldElement) -> FieldElement {
    let words = Zeroizing::new(element.limbs.to_words());
    let inverted = Zeroizing::new(crate::safegcd::invert(&words, &crate::safegcd::SECP256K1_P));
    from_words(&inverted)
}

/// Returns the square root `element^((p + 1) / 4)`, or `None` when `element` is no square,
/// via the 253-squaring, 13-multiplication addition chain for `(p + 1) / 4 = 2^254 - 2^30 - 244`.
pub(crate) fn sqrt(element: &FieldElement) -> Option<FieldElement> {
    let mut scratch = Zeroizing::new([FieldElement::ZERO; SQRT_TEMPORARIES]);
    let [run2, run3, chain, run22, run44, run88] = &mut *scratch;
    *run2 = *element;
    square_repeated_mul(1, element, run2);
    *run3 = *run2;
    square_repeated_mul(1, element, run3);
    *chain = *run3;
    square_repeated_mul(SQUARINGS3, run3, chain);
    square_repeated_mul(SQUARINGS3, run3, chain);
    square_repeated_mul(SQUARINGS2, run2, chain);
    *run22 = *chain;
    square_repeated_mul(SQUARINGS11, chain, run22);
    *run44 = *run22;
    square_repeated_mul(SQUARINGS22, run22, run44);
    *run88 = *run44;
    square_repeated_mul(SQUARINGS44, run44, run88);
    *chain = *run88;
    square_repeated_mul(SQUARINGS88, run88, chain);
    square_repeated_mul(SQUARINGS44, run44, chain);
    square_repeated_mul(SQUARINGS3, run3, chain);
    square_repeated_mul(SQUARINGS23, run22, chain);
    square_repeated_mul(SQUARINGS6, run2, chain);
    square_repeated(SQUARINGS2, chain);
    let squared = Zeroizing::new(square(chain));
    if !is_equivalent(&squared, element) {
        return None;
    }
    Some(*chain)
}

/// Returns whether `element` is zero, whatever form its limbs hold.
pub(crate) fn is_zero(element: &FieldElement) -> bool {
    element.limbs.is_zero()
}

/// Returns whether `left` and `right` hold one value modulo `p`.
pub(crate) fn is_equivalent(left: &FieldElement, right: &FieldElement) -> bool {
    left.limbs.is_equivalent(&right.limbs)
}

/// Returns whether the canonical value of `element` is odd.
pub(crate) fn is_odd(element: &FieldElement) -> bool {
    element.limbs.is_odd()
}

/// Replaces `target` by `source` when `choice` is 1, without a branch or an address that depends
/// on `choice`.
pub(crate) fn conditional_assign(source: &FieldElement, choice: Choice, target: &mut FieldElement) {
    source.limbs.conditional_assign(choice, &mut target.limbs);
}

#[cfg(test)]
mod tests {
    use core::str;

    use testing::SplitMix64;
    use vectors::evm;
    use vectors::table::Row;

    use super::*;

    /// `2^256 - p`, which folds bits 256 and above into the low limb.
    const REDUCTION: u128 = 0x1_0000_03D1;

    /// The largest magnitude any operand carries.
    const MAX_MAGNITUDE: u128 = 8;

    /// Words of a number in the reference arithmetic: one beyond 256 bits.
    const REFERENCE_WORDS: usize = WORD_COUNT + 1;

    /// `p` as a reference number.
    const PRIME: Number = {
        let [first, second, third, fourth] = MODULUS_WORDS;
        [first, second, third, fourth, 0]
    };

    /// A number of five little-endian words.
    type Number = [u64; REFERENCE_WORDS];

    /// Returns `left - right` and whether it borrowed, word by word.
    fn subtract(left: &Number, right: &Number) -> (Number, bool) {
        let mut output = [0_u64; REFERENCE_WORDS];
        let mut borrow = false;
        // reason: the three numbers hold five words each.
        for (slot, (minuend, subtrahend)) in output.iter_mut().zip(left.iter().zip(right)) {
            let (difference, borrowed) = minuend.borrowing_sub(*subtrahend, borrow);
            *slot = difference;
            borrow = borrowed;
        }
        (output, borrow)
    }

    /// Returns `left + right`, word by word, for sums below `2^320`.
    fn sum(left: &Number, right: &Number) -> Number {
        let mut output = [0_u64; REFERENCE_WORDS];
        let mut carry = false;
        // reason: the three numbers hold five words each.
        for (slot, (augend, addend)) in output.iter_mut().zip(left.iter().zip(right)) {
            let (total, carried) = augend.carrying_add(*addend, carry);
            *slot = total;
            carry = carried;
        }
        assert!(!carry);
        output
    }

    /// Returns `2 residue + bit`, then minus `p` when that is at least `p`.
    fn step(residue: &Number, bit: u64) -> Number {
        let mut doubled = [0_u64; REFERENCE_WORDS];
        let mut carry = bit;
        // reason: both numbers hold five words.
        for (slot, word) in doubled.iter_mut().zip(residue) {
            *slot = (word << 1_u32) | carry;
            carry = word >> 63_u32;
        }
        let (reduced, borrowed) = subtract(&doubled, &PRIME);
        if borrowed { doubled } else { reduced }
    }

    /// The bits of `word`, most significant first.
    fn word_bits(word: u64) -> impl Iterator<Item = u64> {
        (0..u64::BITS).rev().map(move |shift| word.unbounded_shr(shift) & 1_u64)
    }

    /// The value of the little-endian `words` modulo `p`, bit by bit.
    fn modulo(words: &[u64]) -> [u64; WORD_COUNT] {
        let mut residue = [0_u64; REFERENCE_WORDS];
        for bit in words.iter().rev().copied().flat_map(word_bits) {
            residue = step(&residue, bit);
        }
        let [first, second, third, fourth, _] = residue;
        [first, second, third, fourth]
    }

    /// The product of two numbers below `2^256`, in eight words.
    fn product(left: &[u64; WORD_COUNT], right: &[u64; WORD_COUNT]) -> [u64; 8] {
        let mut output = [0_u64; 8];
        for (row, left_word) in left.iter().enumerate() {
            let mut carry = 0_u64;
            // reason: row `row` writes four words and its carry from word `row` on, within eight.
            for (slot, right_word) in output.iter_mut().skip(row).zip(right.iter().chain(&[0])) {
                let (low, high) = left_word.carrying_mul_add(*right_word, *slot, carry);
                *slot = low;
                carry = high;
            }
        }
        output
    }

    /// The reference number of a value below `2^256`.
    fn widened(words: &[u64; WORD_COUNT]) -> Number {
        let [first, second, third, fourth] = *words;
        [first, second, third, fourth, 0]
    }

    /// The value of five limbs at any magnitude below `2^64` each.
    fn value_of(element: &FieldElement) -> Number {
        let mut output = [0_u64; REFERENCE_WORDS];
        for (index, limb) in (0_u32..).zip(&element.limbs) {
            let bit = limbs64::LIMB_BITS.strict_mul(index);
            let mut term = [0_u64; REFERENCE_WORDS];
            let word = usize::try_from(bit / u64::BITS).unwrap();
            let shift = bit % u64::BITS;
            term[word] = limb.unbounded_shl(shift);
            if let Some(next) = term.get_mut(word.strict_add(1)) {
                *next = limb.unbounded_shr(u64::BITS.strict_sub(shift));
            }
            output = sum(&output, &term);
        }
        output
    }

    /// The canonical words of `element` by the reference arithmetic.
    fn words(element: &FieldElement) -> [u64; WORD_COUNT] {
        modulo(&value_of(element))
    }

    /// The 32 bytes of the hex text `text`.
    fn hex(text: &str) -> [u8; ENCODED_BYTES] {
        let mut bytes = [0_u8; ENCODED_BYTES];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        assert_eq!(pairs.len(), ENCODED_BYTES);
        // reason: the length of the text is asserted to be two digits per byte.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    /// The element of the hex cell `field` of `row`.
    fn cell(row: &Row, field: &str) -> FieldElement {
        decode(&row.get(field).unwrap().parse_bytes().unwrap()).unwrap()
    }

    /// A canonical element drawn from `generator`.
    fn drawn(generator: &mut SplitMix64) -> FieldElement {
        let words = [generator.draw(), generator.draw(), generator.draw(), generator.draw()];
        FieldElement { limbs: from_words(&words).limbs.reduce() }
    }

    /// `p - 1`.
    fn p_minus_one() -> FieldElement {
        let [low, second, third, fourth, top] = limbs64::MODULUS;
        FieldElement { limbs: [low.strict_sub(1), second, third, fourth, top] }
    }

    #[test]
    fn the_constants_are_p_and_its_derived_values() {
        assert_eq!(from_words(&MODULUS_WORDS).limbs, limbs64::MODULUS);
        let folded = sum(&PRIME, &[u64::try_from(REDUCTION).unwrap(), 0, 0, 0, 0]);
        assert_eq!(folded, [0, 0, 0, 0, 1]);
    }

    #[test]
    fn field_rows_give_their_results() {
        for row in evm::FIELD.rows() {
            let left = cell(&row, "a");
            let right = cell(&row, "b");
            let id = row.get("id").unwrap().as_str();
            assert_eq!(encode(&add(&left, &right)), encode(&cell(&row, "add")), "{id}");
            assert_eq!(encode(&sub(&left, &right)), encode(&cell(&row, "sub")), "{id}");
            assert_eq!(encode(&mul(&left, &right)), encode(&cell(&row, "mul")), "{id}");
            assert_eq!(encode(&square(&left)), encode(&cell(&row, "square_a")), "{id}");
            assert_eq!(encode(&invert(&left)), encode(&cell(&row, "inverse_a")), "{id}");
            let root = encode(&sqrt(&cell(&row, "sqrt_input")).unwrap());
            let roots = [encode(&cell(&row, "sqrt_root_a")), encode(&cell(&row, "sqrt_root_b"))];
            assert!(roots.contains(&root), "{id}");
        }
    }

    #[test]
    fn field_arithmetic_is_correct_at_every_magnitude_the_point_formulas_reach() {
        let mut generator = SplitMix64::new(0x5EC2_5610);
        for _ in 0..20_000_u32 {
            let factor = drawn(&mut generator);
            let magnitude = u128::from(generator.draw()) % MAX_MAGNITUDE;
            let mut accumulated = FieldElement::ZERO;
            let mut expected = FieldElement::ZERO;
            for _ in 0..=magnitude {
                let term = drawn(&mut generator);
                accumulated = add(&accumulated, &term);
                expected = add(&expected, &mul(&term, &factor));
            }
            assert!(is_equivalent(&mul(&accumulated, &factor), &expected));
            assert!(is_equivalent(&square(&accumulated), &mul(&accumulated, &accumulated)));
            let minuend = drawn(&mut generator);
            let difference = sub(&minuend, &accumulated);
            assert!(is_equivalent(&add(&difference, &accumulated), &minuend));
        }
    }

    #[test]
    fn field_boundaries() {
        let p_minus_one = p_minus_one();
        assert!(is_zero(&add(&p_minus_one, &FieldElement::ONE)));
        assert!(is_equivalent(&sub(&FieldElement::ZERO, &FieldElement::ONE), &p_minus_one));
        assert!(is_equivalent(&mul(&p_minus_one, &p_minus_one), &FieldElement::ONE));
        assert_eq!(encode(&mul(&p_minus_one, &p_minus_one)), encode(&FieldElement::ONE));
        assert_eq!(invert(&FieldElement::ZERO).limbs, FieldElement::ZERO.limbs);
        assert!(sqrt(&FieldElement { limbs: [3, 0, 0, 0, 0] }).is_none());
        let modulus = hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f");
        assert!(decode(&modulus).is_none());
        assert!(decode(&[0xFF; 32]).is_none());
        let maximum = hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2e");
        assert_eq!(encode(&decode(&maximum).unwrap()), maximum);
        assert_eq!(encode(&FieldElement::ZERO), [0; 32]);
        let mut one = [0_u8; 32];
        let [.., last] = &mut one;
        *last = 1;
        assert_eq!(encode(&FieldElement::ONE), one);
        assert!(is_odd(&FieldElement::ONE));
        assert!(!is_odd(&p_minus_one));
    }

    #[test]
    fn decoding_reads_big_endian_words_into_limbs() {
        let number = hex("315f1075c9d5f243e185b606e8b05db4fd784d6b6bdc1d51631e9a5079974321");
        let element = decode(&number).unwrap();
        assert_eq!(encode(&element), number);
        assert_eq!(words(&element), limbs64::words_of(&number));
    }

    #[test]
    fn field_arithmetic_bounds_agree_with_independent_wide_integers() {
        let last = p_minus_one();
        let mut repeated = FieldElement::ZERO;
        for _ in 0..MAX_MAGNITUDE {
            repeated = add(&repeated, &last);
        }
        let full = 0xF_FFFF_FFFF_FFFF_u64;
        let top = 0xFFFF_FFFF_FFFF_u64;
        let cases = [
            FieldElement::ZERO,
            FieldElement::ONE,
            last,
            repeated,
            FieldElement { limbs: [full, full, full, full, top] },
            FieldElement { limbs: [full * 8, full * 8, full * 8, full * 8, top * 8] },
            FieldElement { limbs: [full * 8, 0, full * 8, 0, top * 8] },
            FieldElement { limbs: [1 << 52_u32, 0, 0, 0, 0] },
        ];
        for left in &cases {
            let left_value = words(left);
            for right in &cases {
                check_pair(left, right, &left_value, &words(right));
            }
        }
    }

    /// Checks the four operations on `left` and `right` against their canonical values.
    fn check_pair(
        left: &FieldElement,
        right: &FieldElement,
        left_value: &[u64; WORD_COUNT],
        right_value: &[u64; WORD_COUNT],
    ) {
        let (p_less_right, _) = subtract(&PRIME, &widened(right_value));
        let wide_sum = sum(&widened(left_value), &widened(right_value));
        assert_eq!(words(&add(left, right)), modulo(&wide_sum));
        let wide_difference = sum(&widened(left_value), &p_less_right);
        assert_eq!(words(&sub(left, right)), modulo(&wide_difference));
        let product_value = modulo(&product(left_value, right_value));
        assert_eq!(words(&mul(left, right)), product_value);
        assert_eq!(limbs64::words_of(&encode(&mul(left, right))), product_value);
        assert_eq!(words(&square(left)), modulo(&product(left_value, left_value)));
    }
}
