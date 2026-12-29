//! The reduction of a secret big-endian integer of at most 64 bytes, read
//! only through the timing barrier so that the optimizer compiles every
//! step for an unknown operand.

use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::bls12_381::field::montgomery::{self, Modulus};
use crate::wipe;

/// Bytes of the longest integer that a reduction takes.
pub const MAX_WIDE_BYTES: usize = 64;

/// Limbs of the longest integer that a reduction takes.
const WIDE_LIMBS: usize = MAX_WIDE_BYTES / size_of::<u64>();

/// The scratch of a reduction into a field of `N` limbs.
#[clippy::has_significant_drop]
pub struct ReductionScratch<const N: usize> {
    /// The integer, little-endian.
    wide: [u64; WIDE_LIMBS],
    /// Its low `N` limbs.
    low: [u64; N],
    /// Its limbs above the low `N`.
    high: [u64; N],
    /// The low limbs, in Montgomery form.
    low_montgomery: [u64; N],
    /// The high limbs times 2^(64 N), in Montgomery form.
    shifted_high: [u64; N],
    /// The words of the arithmetic.
    montgomery: SecretWords,
}

/// The scratch of the secret reduction of wide input.
#[derive(Debug)]
struct SecretWords {
    /// The carry of the product row.
    carry1: u64,
    /// The carry of the reduction row.
    carry2: u64,
    /// The factor that clears the lowest limb.
    factor: u64,
    /// The carry of an addition.
    carry: u64,
    /// The borrow of a subtraction.
    borrow: u64,
    /// The multiplier word of a product row.
    word: u64,
}

impl SecretWords {
    /// Words of zero.
    pub(crate) const ZERO: Self =
        Self { carry1: 0, carry2: 0, factor: 0, carry: 0, borrow: 0, word: 0 };
}

impl Zeroize for SecretWords {
    // laws: unverified -- wipes secret arithmetic words through foreign zeroize crate
    fn zeroize(&mut self) {
        self.carry1.zeroize();
        self.carry2.zeroize();
        self.factor.zeroize();
        self.carry.zeroize();
        self.borrow.zeroize();
        self.word.zeroize();
    }
}

impl<const N: usize> ReductionScratch<N> {
    /// Scratch of zeros.
    pub const ZERO: Self = Self {
        wide: [0; WIDE_LIMBS],
        low: [0; N],
        high: [0; N],
        low_montgomery: [0; N],
        shifted_high: [0; N],
        montgomery: SecretWords::ZERO,
    };
}

impl<const N: usize> Zeroize for ReductionScratch<N> {
    // laws: unverified -- wipes wide reduction scratch words through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::words(&mut self.wide);
        wipe::words(&mut self.low);
        wipe::words(&mut self.high);
        wipe::words(&mut self.low_montgomery);
        wipe::words(&mut self.shifted_high);
        self.montgomery.zeroize();
    }
}

impl<const N: usize> Drop for ReductionScratch<N> {
    // laws: unverified -- wipes wide reduction scratch words on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl<const N: usize> ZeroizeOnDrop for ReductionScratch<N> {}

impl<const N: usize> fmt::Debug for ReductionScratch<N> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReductionScratch(<redacted>)")
    }
}

/// Reduces the big-endian `bytes`, at most [`MAX_WIDE_BYTES`] long, modulo the prime and returns
/// the result in Montgomery form, for a caller that holds the timing mode.
pub(crate) fn reduce_wide<const N: usize>(
    bytes: &[u8],
    modulus: &Modulus<N>,
    scratch: &mut ReductionScratch<N>,
) -> [u64; N] {
    scratch.wide = [0; WIDE_LIMBS];
    load_words(bytes, &mut scratch.wide);
    let mut high_words = scratch.wide.iter().skip(N);
    // reason: `low` and `high` hold `N` limbs, and `wide` at least `N`.
    for ((low, high), wide) in scratch.low.iter_mut().zip(&mut scratch.high).zip(&scratch.wide) {
        copy_word(*wide, low);
        match high_words.next() {
            Some(word) => copy_word(*word, high),
            None => *high = 0,
        }
    }
    reduce_canonical(
        modulus.canonical_reductions(),
        modulus,
        &mut scratch.montgomery,
        &mut scratch.low,
    );
    reduce_canonical(
        modulus.high_reductions(),
        modulus,
        &mut scratch.montgomery,
        &mut scratch.high,
    );
    mul_rows(
        &scratch.low,
        modulus.r2(),
        modulus,
        &mut scratch.montgomery,
        &mut scratch.low_montgomery,
    );
    conditional_subtract_out_of_line(modulus, &mut scratch.montgomery, &mut scratch.low_montgomery);
    mul_rows(
        &scratch.high,
        modulus.r3(),
        modulus,
        &mut scratch.montgomery,
        &mut scratch.shifted_high,
    );
    conditional_subtract_out_of_line(modulus, &mut scratch.montgomery, &mut scratch.shifted_high);
    add_reduced(&scratch.low_montgomery, &scratch.shifted_high, modulus, &mut scratch.montgomery)
}

/// Reduces the big-endian `bytes`, exactly `8 N` long, modulo the prime and returns a borrow of
/// the canonical limbs in `scratch`, for a caller that holds the timing mode.
pub(crate) fn reduce_canonical_bytes<'scratch, const N: usize>(
    bytes: &[u8],
    modulus: &Modulus<N>,
    scratch: &'scratch mut ReductionScratch<N>,
) -> &'scratch [u64; N] {
    scratch.wide = [0; WIDE_LIMBS];
    load_words(bytes, &mut scratch.wide);
    // reason: `low` holds `N` limbs, and `wide` at least `N`.
    for (low, wide) in scratch.low.iter_mut().zip(&scratch.wide) {
        copy_word(*wide, low);
    }
    reduce_canonical(
        modulus.canonical_reductions(),
        modulus,
        &mut scratch.montgomery,
        &mut scratch.low,
    );
    &scratch.low
}

/// Ors the big-endian `bytes` into the little-endian `words`.
// reason: kept out of line as a barrier so that the load of each secret byte is compiled once,
// for an unknown operand.
#[inline(never)]
fn load_words(bytes: &[u8], words: &mut [u64; WIDE_LIMBS]) {
    let (head, chunks) = bytes.as_rchunks::<{ size_of::<u64>() }>();
    let mut slots = words.iter_mut();
    // reason: a caller passes at most `MAX_WIDE_BYTES` bytes, so the full chunks and the head
    // together are at most as many as the words; a chunk without a word would be dropped, and
    // none is.
    for (chunk, slot) in chunks.iter().rev().zip(slots.by_ref()) {
        *slot = big_endian_word(chunk);
    }
    if let Some(slot) = slots.next() {
        *slot = big_endian_word(head);
    }
}

/// Returns the big-endian integer of at most eight `bytes`, each read through the timing barrier.
fn big_endian_word(bytes: &[u8]) -> u64 {
    let mut word: u64 = 0;
    for byte in bytes {
        word = (word << u8::BITS) | u64::from(bittensor_timing::opaque(*byte));
    }
    word
}

/// Copies one secret word through the timing barrier.
// reason: kept out of line as a barrier so that the copy is a load and a store of an unknown
// operand.
#[inline(never)]
fn copy_word(value: u64, output: &mut u64) {
    *output = bittensor_timing::opaque_u64(value);
}

/// Subtracts the prime from `value` `reductions` times, each time only when `value` is at least
/// the prime.
fn reduce_canonical<const N: usize>(
    reductions: usize,
    modulus: &Modulus<N>,
    words: &mut SecretWords,
    value: &mut [u64; N],
) {
    for _ in 0..reductions {
        conditional_subtract_out_of_line(modulus, words, value);
    }
}

/// Writes `left * right / R` modulo the prime, not yet reduced below it, into `output`, one row at
/// a time.
fn mul_rows<const N: usize>(
    left: &[u64; N],
    right: &[u64; N],
    modulus: &Modulus<N>,
    words: &mut SecretWords,
    output: &mut [u64; N],
) {
    *output = [0; N];
    for right_word in right {
        mul_row(left, *right_word, modulus, words, output);
    }
}

/// Adds the product row of `right_word` to `output` and divides by 2^64.
// reason: kept out of line as a barrier so that each row is compiled once, for unknown operands.
#[inline(never)]
fn mul_row<const N: usize>(
    left: &[u64; N],
    right_word: u64,
    modulus: &Modulus<N>,
    words: &mut SecretWords,
    output: &mut [u64; N],
) {
    let (
        Some((first_slot, rest_slots)),
        Some((first_left, rest_left)),
        Some((first_mod, rest_mod)),
    ) = (output.split_first_mut(), left.split_first(), modulus.limbs().split_first())
    else {
        return;
    };
    words.word = bittensor_timing::opaque_u64(right_word);
    words.carry1 = 0;
    words.carry2 = 0;
    let SecretWords { carry1, carry2, factor, word, carry: _, borrow: _ } = words;
    let first_row = montgomery::multiply_accumulate(
        bittensor_timing::opaque_u64(*first_slot),
        bittensor_timing::opaque_u64(*first_left),
        *word,
        carry1,
    );
    // reason: the Montgomery reduction factor intentionally wraps modulo 2^64.
    *factor = first_row.wrapping_mul(modulus.inverse());
    let _: u64 = montgomery::multiply_accumulate(first_row, *factor, *first_mod, carry2);
    let mut lower = first_slot;
    // reason: all three tails hold `N - 1` limbs.
    for ((slot, left_word), modulus_word) in rest_slots.iter_mut().zip(rest_left).zip(rest_mod) {
        let row = montgomery::multiply_accumulate(
            bittensor_timing::opaque_u64(*slot),
            bittensor_timing::opaque_u64(*left_word),
            *word,
            carry1,
        );
        *lower = montgomery::multiply_accumulate(row, *factor, *modulus_word, carry2);
        lower = slot;
    }
    // reason: top limb of BLS12-381 moduli is `< 2^63`, so `carry1 + carry2 < 2^64`.
    *lower = carry1.wrapping_add(*carry2);
}

/// Returns `left + right` modulo the prime, for reduced operands.
// reason: kept out of line as a barrier so that the sum is compiled for unknown operands.
#[inline(never)]
fn add_reduced<const N: usize>(
    left: &[u64; N],
    right: &[u64; N],
    modulus: &Modulus<N>,
    words: &mut SecretWords,
) -> [u64; N] {
    let mut output = [0; N];
    words.carry = 0;
    // reason: the three arrays hold `N` limbs by their types.
    for ((slot, left_word), right_word) in output.iter_mut().zip(left).zip(right) {
        let (sum, overflow) = bittensor_timing::opaque_u64(*left_word)
            .carrying_add(bittensor_timing::opaque_u64(*right_word), words.carry != 0);
        *slot = sum;
        words.carry = u64::from(overflow);
    }
    conditional_subtract_in_place(modulus, words, &mut output);
    output
}

/// Subtracts the prime from `value` when `value` is at least the prime.
// reason: kept out of line as a barrier so that the subtraction is compiled for an unknown
// operand.
#[inline(never)]
fn conditional_subtract_out_of_line<const N: usize>(
    modulus: &Modulus<N>,
    words: &mut SecretWords,
    value: &mut [u64; N],
) {
    conditional_subtract_in_place(modulus, words, value);
}

/// Subtracts the prime from `value`, then adds it back when the subtraction borrowed.
fn conditional_subtract_in_place<const N: usize>(
    modulus: &Modulus<N>,
    words: &mut SecretWords,
    value: &mut [u64; N],
) {
    words.borrow = 0;
    // reason: both arrays hold `N` limbs by their types.
    for (slot, modulus_word) in value.iter_mut().zip(modulus.limbs()) {
        let (difference, under) =
            bittensor_timing::opaque_u64(*slot).borrowing_sub(*modulus_word, words.borrow != 0);
        *slot = difference;
        words.borrow = u64::from(under);
    }
    let addends = bittensor_timing::select(
        *modulus.limbs(),
        [0; N],
        bittensor_timing::Choice::from_low_bit(montgomery::low_byte(words.borrow)),
    );
    words.carry = 0;
    // reason: both arrays hold `N` limbs by their types.
    for (slot, addend) in value.iter_mut().zip(&addends) {
        let (sum, overflow) =
            bittensor_timing::opaque_u64(*slot).carrying_add(*addend, words.carry != 0);
        *slot = sum;
        words.carry = u64::from(overflow);
    }
}
