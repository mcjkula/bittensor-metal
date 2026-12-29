//! Unsigned integers of 512 bits, by schoolbook arithmetic on eight words:
//! the independent side of the wide-integer comparisons.

use core::cmp::Ordering;

/// Words of a wide integer.
const WORDS: usize = 8;

/// Bits of a wide integer.
const BITS: u32 = 512;

/// Bytes of a word.
const WORD_BYTES: usize = 8;

/// Position of the top bit of a word.
const SIGN_SHIFT: u32 = u64::BITS - 1;

/// An unsigned integer below 2^512, least significant word first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wide([u64; WORDS]);

impl Wide {
    /// Zero.
    pub(crate) const ZERO: Self = Self([0; WORDS]);

    /// The order L of the Edwards25519 prime subgroup.
    pub(crate) const ORDER: Self =
        Self([0x5812_631A_5CF5_D3ED, 0x14DE_F9DE_A2F7_9CD6, 0, 0x1000_0000_0000_0000, 0, 0, 0, 0]);

    /// The field prime p = 2^255 - 19.
    pub(crate) const PRIME: Self =
        Self([0xFFFF_FFFF_FFFF_FFED, u64::MAX, u64::MAX, 0x7FFF_FFFF_FFFF_FFFF, 0, 0, 0, 0]);

    /// Returns the integer of the words, least significant first.
    pub(crate) fn from_words(words: &[u64]) -> Self {
        let mut value = Self::ZERO;
        // reason: a caller passes at most eight words; the rest stay zero.
        for (word, source) in value.0.iter_mut().zip(words) {
            *word = *source;
        }
        value
    }

    /// Returns the integer of the little-endian `bytes`, whole words of
    /// them and at most eight.
    pub(crate) fn from_le_bytes<const N: usize>(bytes: &[u8; N]) -> Self {
        let mut value = Self::ZERO;
        // reason: a caller passes at most eight words of bytes; the rest stay zero.
        for (word, chunk) in value.0.iter_mut().zip(bytes.as_chunks::<WORD_BYTES>().0) {
            *word = u64::from_le_bytes(*chunk);
        }
        value
    }

    /// Returns 2^bits, for `bits` below 512.
    pub(crate) fn power_of_two(bits: u32) -> Self {
        let mut value = Self::ZERO;
        let index = usize::try_from(bits.checked_div_euclid(u64::BITS).unwrap()).unwrap();
        value.0[index] = 1_u64.unbounded_shl(bits.checked_rem_euclid(u64::BITS).unwrap());
        value
    }

    /// Returns `(left * right) mod modulus` for operands below the modulus.
    pub(crate) fn mul_mod(left: Self, right: Self, modulus: Self) -> Self {
        left.checked_mul(right).expect("operands below 2^256 multiply within 512 bits").rem(modulus)
    }

    /// Returns `base^exponent mod modulus`.
    pub(crate) fn pow_mod(base: Self, exponent: Self, modulus: Self) -> Self {
        let mut result = Self::from_words(&[1]).rem(modulus);
        let mut square = base.rem(modulus);
        for position in 0..BITS {
            if exponent.bit(position) == 1 {
                result = Self::mul_mod(result, square, modulus);
            }
            square = Self::mul_mod(square, square, modulus);
        }
        result
    }

    /// Returns the low 32 bytes, little-endian; the value must be below
    /// 2^256.
    pub(crate) fn to_le_bytes_32(self) -> [u8; 32] {
        let [low @ .., high0, high1, high2, high3] = self.0;
        assert_eq!([high0, high1, high2, high3], [0; 4], "the value needs more than 32 bytes");
        let mut bytes = [0_u8; 32];
        // reason: the 32 bytes are four chunks of eight, one per low word.
        for (chunk, word) in bytes.as_chunks_mut::<WORD_BYTES>().0.iter_mut().zip(&low) {
            *chunk = word.to_le_bytes();
        }
        bytes
    }

    /// Returns the 64 bytes, little-endian.
    pub(crate) fn to_le_bytes_64(self) -> [u8; 64] {
        let mut bytes = [0_u8; 64];
        // reason: the 64 bytes are eight chunks of eight, one per word.
        for (chunk, word) in bytes.as_chunks_mut::<WORD_BYTES>().0.iter_mut().zip(&self.0) {
            *chunk = word.to_le_bytes();
        }
        bytes
    }

    /// Returns the value modulo 2^256.
    pub(crate) fn low_256(self) -> Self {
        let [low @ .., _, _, _, _] = self.0;
        Self::from_words(&low)
    }

    /// Returns the sum, or `None` past 2^512.
    pub(crate) fn checked_add(self, other: Self) -> Option<Self> {
        let mut sum = Self::ZERO;
        let mut carry = false;
        // reason: the three integers hold eight words each.
        for ((word, left), right) in sum.0.iter_mut().zip(&self.0).zip(&other.0) {
            let (partial, first) = left.overflowing_add(*right);
            let (total, second) = partial.overflowing_add(u64::from(carry));
            *word = total;
            carry = first || second;
        }
        if carry { None } else { Some(sum) }
    }

    /// Returns the difference, or `None` below zero.
    pub(crate) fn checked_sub(self, other: Self) -> Option<Self> {
        let mut difference = Self::ZERO;
        let mut borrow = false;
        // reason: the three integers hold eight words each.
        for ((word, left), right) in difference.0.iter_mut().zip(&self.0).zip(&other.0) {
            let (partial, first) = left.overflowing_sub(*right);
            let (total, second) = partial.overflowing_sub(u64::from(borrow));
            *word = total;
            borrow = first || second;
        }
        if borrow { None } else { Some(difference) }
    }

    /// Returns the product modulo 2^512.
    pub(crate) fn wrapping_mul(self, other: Self) -> Self {
        let [low @ .., _, _, _, _, _, _, _, _] = self.full_product(other);
        Self(low)
    }

    /// Returns the product, or `None` past 2^512.
    pub(crate) fn checked_mul(self, other: Self) -> Option<Self> {
        let [low @ .., high0, high1, high2, high3, high4, high5, high6, high7] =
            self.full_product(other);
        let high = [high0, high1, high2, high3, high4, high5, high6, high7];
        if high.iter().all(|word| *word == 0) { Some(Self(low)) } else { None }
    }

    /// Returns the remainder of the division by `modulus`, by binary long
    /// division.
    pub(crate) fn rem(self, modulus: Self) -> Self {
        let mut remainder = Self::ZERO;
        for position in (0..BITS).rev() {
            remainder = remainder.shifted_left_one();
            remainder.0[0] |= self.bit(position);
            if remainder.cmp(&modulus) != Ordering::Less {
                remainder =
                    remainder.checked_sub(modulus).expect("the remainder is at least the modulus");
            }
        }
        remainder
    }

    /// Returns bit `position` of the value, below 512.
    fn bit(self, position: u32) -> u64 {
        let index = usize::try_from(position.checked_div_euclid(u64::BITS).unwrap()).unwrap();
        self.0[index].unbounded_shr(position.checked_rem_euclid(u64::BITS).unwrap()) & 1
    }

    /// Returns the product in sixteen words.
    fn full_product(self, other: Self) -> [u64; 2 * WORDS] {
        let mut product = [0_u64; 2 * WORDS];
        for (row, left) in self.0.iter().enumerate() {
            let mut carry = 0_u128;
            let mut cells = product.iter_mut().skip(row);
            // reason: row `row` of sixteen cells has eight cells from `row` on, and one more for
            // the carry.
            for (right, cell) in other.0.iter().zip(cells.by_ref()) {
                // The sum is at most (2^64 - 1)^2 + 2 (2^64 - 1) = 2^128 - 1.
                let total = u128::from(*left)
                    .wrapping_mul(u128::from(*right))
                    .wrapping_add(u128::from(*cell))
                    .wrapping_add(carry);
                *cell = low_word(total);
                carry = total >> u64::BITS;
            }
            *cells.next().expect("the row has a cell after its eight") = low_word(carry);
        }
        product
    }

    /// Returns the value times two, modulo 2^512.
    fn shifted_left_one(self) -> Self {
        let mut shifted = Self::ZERO;
        let mut carry = 0_u64;
        // reason: both integers hold eight words.
        for (word, source) in shifted.0.iter_mut().zip(&self.0) {
            *word = (source << 1_u32) | carry;
            carry = source >> SIGN_SHIFT;
        }
        shifted
    }
}

impl PartialOrd for Wide {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Wide {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}

#[test]
fn the_constants_are_the_order_and_the_prime() {
    let two_252 = Wide::power_of_two(252);
    let low = Wide::from_words(&[0x5812_631A_5CF5_D3ED, 0x14DE_F9DE_A2F7_9CD6]);
    assert_eq!(two_252.checked_add(low), Some(Wide::ORDER));
    let two_255 = Wide::power_of_two(255);
    assert_eq!(two_255.checked_sub(Wide::from_words(&[19])), Some(Wide::PRIME));
    assert_eq!(
        Wide::from_words(&[1_000_003]).rem(Wide::from_words(&[1_000])),
        Wide::from_words(&[3])
    );
}

/// Returns the low 64 bits of `value`.
fn low_word(value: u128) -> u64 {
    u64::try_from(value & u128::from(u64::MAX)).expect("the mask leaves 64 bits")
}
