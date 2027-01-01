//! Constant-time selection, comparison and the optimizer barriers they rely on.
//!
//! [`select`] and [`Select::select_into`] choose between two values by a
//! mask, [`eql`] and [`eql_bytes`] read every byte before they decide, and
//! [`opaque`] hides a value from the optimizer so that neither turns back
//! into a branch. [`read_opaque`] reads words that the optimizer must load
//! as written. [`DataIndependentTiming`] holds the `AArch64` processor in its
//! data-independent timing mode while secrets are handled.

#![no_std]
#![expect(
    unsafe_code,
    reason = "inline assembly for the barrier and the processor timing mode, and volatile \
              accesses for the barrier under Miri and WebAssembly, for opaque operand reads and \
              for the stack wipe: UNSAFE-2 entries 2 and 6"
)]

use core::{mem, ptr};

#[cfg(not(any(miri, target_family = "wasm")))]
mod barrier;
#[cfg(any(miri, target_family = "wasm"))]
mod barrier_portable;
#[cfg(all(target_arch = "aarch64", target_feature = "dit", target_feature = "sb", not(miri)))]
mod dit;
#[cfg(not(all(
    target_arch = "aarch64",
    target_feature = "dit",
    target_feature = "sb",
    not(miri)
)))]
mod dit_portable;

/// A choice between two values, made without a branch: 1 selects the first
/// value and 0 the second.
///
/// Every value holds 0 or 1, so the mask built from it has every bit set or none.
#[derive(Debug, Clone, Copy)]
pub struct Choice(u8);

impl Choice {
    /// Keeps the lowest bit of `word`.
    pub const fn from_low_bit(word: u8) -> Self {
        Self(word & 1)
    }

    /// Returns the bit: 1 or 0.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// The data-independent timing mode of an `AArch64` processor, held for the
/// life of the value.
///
/// Creating the value sets DIT when built for an `AArch64` target with `+dit,+sb`, so that
/// data-processing instructions take a time that does not depend on their operands, and then
/// issues SB, so that no later instruction runs speculatively before the mode holds. Dropping the
/// value clears DIT again, unless it was already set when the value was created; values therefore
/// nest. On other targets, under Miri, and on WebAssembly, the value falls back to a portable
/// compiler barrier.
#[derive(Debug)]
#[must_use]
#[clippy::has_significant_drop]
pub struct DataIndependentTiming {
    /// Whether DIT was set when the value was created.
    was_enabled: bool,
}

impl DataIndependentTiming {
    /// Sets DIT and issues SB.
    pub fn enable() -> Self {
        Self { was_enabled: enable_dit() }
    }
}

impl Drop for DataIndependentTiming {
    fn drop(&mut self) {
        if !self.was_enabled {
            disable_dit();
        }
    }
}

/// A value that [`select`] chooses without a branch: an unsigned integer,
/// or a fixed array of them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be selected in constant time",
    note = "the selectable values are u8, u32 and u64, and fixed arrays of them"
)]
pub trait Select: Copy {
    /// Writes `selected` to `output` when `choice` is 1 and `other` when it is
    /// 0, with no branch and no address that depends on `choice`.
    fn select_into(selected: &Self, other: &Self, choice: Choice, output: &mut Self);
}

/// Implements [`Select`] for each listed unsigned integer and for the fixed
/// arrays of it.
///
/// `impl_select!(u8)` expands to:
///
/// ```text
/// impl Select for u8 {
///     fn select_into(selected: &Self, other: &Self, choice: Choice, output: &mut Self) {
///         let mask = <u8>::from(opaque(choice.get())).wrapping_neg();
///         *output = *other ^ (mask & (*other ^ *selected));
///     }
/// }
///
/// impl<const N: usize> Select for [u8; N] {
///     fn select_into(selected: &Self, other: &Self, choice: Choice, output: &mut Self) {
///         let mask = <u8>::from(opaque(choice.get())).wrapping_neg();
///         // reason: the three arrays hold `N` words by their type.
///         for ((word, selected_word), other_word) in output.iter_mut().zip(selected).zip(other) {
///             *word = other_word ^ (mask & (other_word ^ selected_word));
///         }
///     }
/// }
/// ```
macro_rules! impl_select {
    ($($word:ty),+) => {
        $(
            impl Select for $word {
                fn select_into(selected: &Self, other: &Self, choice: Choice, output: &mut Self) {
                    let mask = <$word>::from(opaque(choice.get())).wrapping_neg();
                    *output = *other ^ (mask & (*other ^ *selected));
                }
            }

            impl<const N: usize> Select for [$word; N] {
                fn select_into(selected: &Self, other: &Self, choice: Choice, output: &mut Self) {
                    let mask = <$word>::from(opaque(choice.get())).wrapping_neg();
                    // reason: the three arrays hold `N` words by their type.
                    for ((word, selected_word), other_word) in output.iter_mut().zip(selected).zip(other) {
                        *word = other_word ^ (mask & (other_word ^ selected_word));
                    }
                }
            }
        )+
    };
}

impl_select!(u8, u32, u64);

/// Clears DIT.
fn disable_dit() {
    cfg_select! {
        all(target_arch = "aarch64", target_feature = "dit", target_feature = "sb", not(miri)) => {
            dit::disable();
        }
        _ => {
            dit_portable::disable();
        }
    }
}

/// Sets DIT unless it is set already, then issues SB, and returns whether
/// DIT was set before.
fn enable_dit() -> bool {
    cfg_select! {
        all(target_arch = "aarch64", target_feature = "dit", target_feature = "sb", not(miri)) => {
            dit::enable()
        }
        _ => dit_portable::enable(),
    }
}

/// Returns whether two fixed byte arrays are equal, after reading every byte
/// of both.
pub fn eql<const N: usize>(left: &[u8; N], right: &[u8; N]) -> bool {
    let mut difference: u8 = 0;
    // reason: both arrays hold `N` bytes by their type.
    for (left_byte, right_byte) in left.iter().zip(right) {
        difference |= left_byte ^ right_byte;
    }
    is_zero(difference)
}

/// Returns whether two byte strings are equal.
///
/// A difference in length is public and returns `false` at once. Strings of
/// equal length are compared by reading every byte of both.
pub fn eql_bytes(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference: u8 = 0;
    // reason: the guard above returned when the lengths differ.
    for (left_byte, right_byte) in left.iter().zip(right) {
        difference |= left_byte ^ right_byte;
    }
    is_zero(difference)
}

/// Returns `value` after a barrier the optimizer cannot see through.
///
/// The optimizer can then neither turn a mask built from the value back into
/// a branch nor move the use of the value past a later volatile instruction.
pub fn opaque(value: u8) -> u8 {
    cfg_select! {
        any(miri, target_family = "wasm") => barrier_portable::opaque(value),
        _ => barrier::opaque(value),
    }
}

/// Returns `value` after a barrier the optimizer cannot see through.
///
/// The optimizer can then neither fold the value into the computation that
/// follows nor move that computation before it: a word passed through it is
/// computed where the source computes it and kept as one value.
pub fn opaque_u32(value: u32) -> u32 {
    cfg_select! {
        any(miri, target_family = "wasm") => barrier_portable::opaque_u32(value),
        _ => barrier::opaque_u32(value),
    }
}

/// Returns `value` after a barrier the optimizer cannot see through, as
/// [`opaque_u32`] does for a 32-bit word.
pub fn opaque_u64(value: u64) -> u64 {
    cfg_select! {
        any(miri, target_family = "wasm") => barrier_portable::opaque_u64(value),
        _ => barrier::opaque_u64(value),
    }
}

/// Returns whether the low bit of `bit` is set, after passing it through the
/// barrier so that the optimizer cannot branch on or fold the expression that
/// produced it.
pub fn opaque_predicate(bit: u8) -> bool {
    (opaque(bit) & 1) == 1
}

/// Returns whether `value` is zero, after passing it through the barrier and
/// deriving the predicate by arithmetic rather than a comparison the optimizer
/// may branch on.
pub fn is_zero_u32(value: u32) -> bool {
    let observed = opaque_u32(value);
    let [low, ..] =
        ((observed | observed.wrapping_neg()).wrapping_shr(u32::BITS - 1) ^ 1).to_le_bytes();
    opaque_predicate(low)
}

/// Returns whether `value` is zero, after passing it through the barrier and
/// deriving the predicate by arithmetic rather than a comparison the optimizer
/// may branch on.
pub fn is_zero_u64(value: u64) -> bool {
    let observed = opaque_u64(value);
    let [low, ..] =
        ((observed | observed.wrapping_neg()).wrapping_shr(u64::BITS - 1) ^ 1).to_le_bytes();
    opaque_predicate(low)
}

/// Returns a copy of `words`, read by volatile loads.
///
/// The optimizer can neither replace the words by a value it already knows
/// nor merge the read with another read of the same memory, so the
/// arithmetic on them is compiled for an unknown operand, as written.
pub fn read_opaque<W: Select, const N: usize>(words: &[W; N]) -> [W; N] {
    // SAFETY: `words` is a shared reference, so the array behind it is aligned, initialized and
    // valid for a read of its whole size. The read is volatile, so it is neither removed nor
    // folded into a known value.
    unsafe { ptr::read_volatile(words) }
}

/// Returns `selected` when `choice` is 1 and `other` when it is 0, with no
/// branch and no address that depends on `choice`.
pub fn select<T: Select>(selected: T, other: T, choice: Choice) -> T {
    let mut output = other;
    T::select_into(&selected, &other, choice, &mut output);
    output
}

/// Overwrites with zeros the `WORDS` 32-bit words of stack below the caller's
/// frame, where the frames of the calls it has returned from lie.
///
/// Registers that a secret computation spills, and the temporaries the
/// compiler gives its by-value results, stay in those frames after the
/// calls return, where no wipe in the source reaches them. The caller names
/// the depth that its secret calls reach on the Cortex-M33, so that the wipe
/// stays within the stack they have used already. Neither this function nor
/// the loop it calls saves a register of the caller but the frame pointer and
/// the return address, so a secret word in a callee-saved register is not
/// copied into their frames.
// reason: barrier keeping the wipe frame below the caller's frame, over the dead frames of its
// calls; inlined, it would be part of the caller's frame and reach none of them.
#[inline(never)]
#[expect(
    clippy::disallowed_types,
    reason = "the area is written once, by the volatile loop: initialized on the Cortex-M33, it \
              was cleared first by a call of `__aeabi_memclr` over all 1,656 bytes of a \
              414-word wipe, and the function saved the caller's r4 for it"
)]
pub fn wipe_stack<const WORDS: usize>() {
    let mut area = mem::MaybeUninit::<[u32; WORDS]>::uninit();
    // SAFETY: the pointer addresses `WORDS` aligned words of `area`, a local that nothing else
    // borrows, so each is valid for a write.
    unsafe { wipe_words(area.as_mut_ptr().cast::<u32>(), WORDS) };
}

/// Writes zero to the `count` words from `first` by volatile writes, which
/// are not removed although nothing reads the words again.
///
/// # Safety
///
/// `count` aligned words from `first` are valid for a write, and nothing
/// else accesses them during the call.
// reason: kept out of line, so that every depth of [`wipe_stack`] shares one loop; inlined on
// the Cortex-M33, it was unrolled into 324 bytes for a depth of 432 words.
#[inline(never)]
unsafe fn wipe_words(first: *mut u32, count: usize) {
    for index in 0..count {
        // SAFETY: `index` is below `count`, so the caller guarantees the word is valid for the
        // write.
        unsafe { ptr::write_volatile(first.wrapping_add(index), 0) };
    }
}

/// Returns whether `difference` is zero, by arithmetic on the value behind
/// the barrier rather than by a comparison the optimizer may branch on.
fn is_zero(difference: u8) -> bool {
    let observed = opaque(difference);
    let zero_bit = (observed | observed.wrapping_neg()).wrapping_shr(u8::BITS - 1) ^ 1;
    opaque_predicate(zero_bit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_from_low_bit_keeps_only_the_lowest_bit() {
        for (word, bit) in [(0_u8, 0_u8), (1, 1), (2, 0), (3, 1), (0xFE, 0), (0xFF, 1)] {
            assert_eq!(Choice::from_low_bit(word).get(), bit, "word {word:#X}");
        }
    }

    #[test]
    fn select_preserves_integers() {
        assert_eq!(select(0x1122_u64, 0xAABB, Choice::from_low_bit(1)), 0x1122);
        assert_eq!(select(0x1122_u64, 0xAABB, Choice::from_low_bit(0)), 0xAABB);
    }

    #[test]
    fn select_preserves_integer_arrays() {
        let selected = [1_u8, 2, 3, 4];
        let other = [5_u8, 6, 7, 8];
        assert_eq!(select(selected, other, Choice::from_low_bit(1)), selected);
        assert_eq!(select(selected, other, Choice::from_low_bit(0)), other);
    }

    #[test]
    fn select_into_writes_the_chosen_array() {
        let selected = [1_u8, 2, 3, 4];
        let other = [5_u8, 6, 7, 8];
        let mut output = [0_u8; 4];
        Select::select_into(&selected, &other, Choice::from_low_bit(1), &mut output);
        assert_eq!(output, selected);
        Select::select_into(&selected, &other, Choice::from_low_bit(0), &mut output);
        assert_eq!(output, other);
    }

    #[test]
    fn select_preserves_every_word_width() {
        let chosen = Choice::from_low_bit(1);
        let passed = Choice::from_low_bit(0);
        assert_eq!(select(0xA5_u8, 0x5A, chosen), 0xA5);
        assert_eq!(select(0xA5_u8, 0x5A, passed), 0x5A);
        assert_eq!(select(0xDEAD_BEEF_u32, 0x0123_4567, chosen), 0xDEAD_BEEF);
        assert_eq!(select(0xDEAD_BEEF_u32, 0x0123_4567, passed), 0x0123_4567);
        assert_eq!(select([u32::MAX, 0], [0, u32::MAX], chosen), [u32::MAX, 0]);
        assert_eq!(select([u64::MAX, 0], [0, u64::MAX], passed), [0, u64::MAX]);
    }

    #[test]
    fn eql_consumes_the_full_value() {
        let expected = [1_u8, 2, 3, 4];
        let first_difference = [0_u8, 2, 3, 4];
        let last_difference = [1_u8, 2, 3, 0];
        assert!(eql(&expected, &expected));
        assert!(!eql(&first_difference, &expected));
        assert!(!eql(&last_difference, &expected));
    }

    #[test]
    fn eql_accepts_empty_arrays() {
        assert!(eql(&[], &[]));
    }

    #[test]
    fn eql_compares_integer_arrays_by_their_bytes() {
        let array = [1_u8, 0, 0, 1, 0xFF, 0xFF];
        let different_array = [1_u8, 0, 0, 1, 0xFE, 0xFF];
        assert!(eql(&array, &array));
        assert!(!eql(&array, &different_array));
        let signed_array = [0xFF_u8, 0xFF, 0xFE, 0xFF];
        let different_signed_array = [0xFF_u8, 0xFF, 0xFD, 0xFF];
        assert!(eql(&signed_array, &signed_array));
        assert!(!eql(&signed_array, &different_signed_array));
    }

    #[test]
    fn eql_rejects_every_single_bit_difference() {
        let expected = [0_u8; 3];
        for byte in 0..3_usize {
            for bit in 0..u8::BITS {
                let mut different = expected;
                different[byte] = 1_u8.checked_shl(bit).unwrap();
                assert!(!eql(&different, &expected), "byte {byte} bit {bit}");
            }
        }
    }

    #[test]
    fn eql_bytes_consumes_the_full_equal_length_input() {
        let expected = [1_u8, 2, 3, 4];
        let first_difference = [0_u8, 2, 3, 4];
        let last_difference = [1_u8, 2, 3, 0];
        assert!(eql_bytes(&expected, &expected));
        assert!(!eql_bytes(&first_difference, &expected));
        assert!(!eql_bytes(&last_difference, &expected));
    }

    #[test]
    fn eql_bytes_rejects_a_length_difference() {
        let expected = [1_u8, 2, 3, 4];
        assert!(!eql_bytes(&expected[..3], &expected));
        assert!(!eql_bytes(&expected, &expected[..3]));
    }

    #[test]
    fn read_opaque_returns_every_word() {
        let words = [0_u64, 1, u64::MAX, 0x0123_4567_89AB_CDEF, 1 << 63_u32];
        assert_eq!(read_opaque(&words), words);
        assert_eq!(read_opaque(&[0_u64; 0]), []);
        assert_eq!(read_opaque(&[0xA5_u8, 0, u8::MAX]), [0xA5, 0, u8::MAX]);
    }

    #[test]
    fn opaque_returns_its_input() {
        for value in 0..=u8::MAX {
            assert_eq!(opaque(value), value, "value {value}");
        }
    }

    #[test]
    fn wide_opaque_returns_its_input() {
        for shift in 0..u64::BITS {
            let value = 0xA5C3_0F96_5A3C_F069_u64.rotate_left(shift);
            assert_eq!(opaque_u64(value), value, "value {value:#X}");
            let [b0, b1, b2, b3, ..] = value.to_le_bytes();
            let word = u32::from_le_bytes([b0, b1, b2, b3]);
            assert_eq!(opaque_u32(word), word, "word {word:#X}");
        }
        assert_eq!((opaque_u32(u32::MAX), opaque_u64(u64::MAX)), (u32::MAX, u64::MAX));
    }

    #[test]
    fn is_zero_holds_only_for_zero() {
        for value in 0..=u8::MAX {
            assert_eq!(is_zero(value), value == 0, "value {value}");
        }
    }

    #[test]
    fn opaque_predicate_returns_the_low_bit() {
        for value in 0..=u8::MAX {
            assert_eq!(opaque_predicate(value), (value & 1) == 1, "value {value}");
        }
    }

    #[test]
    fn is_zero_u32_holds_only_for_zero() {
        assert!(is_zero_u32(0));
        let one: u32 = 1;
        for shift in 0..u32::BITS {
            let value = one.wrapping_shl(shift);
            assert!(!is_zero_u32(value), "shift {shift}");
        }
        assert!(!is_zero_u32(u32::MAX));
    }

    #[test]
    fn is_zero_u64_holds_only_for_zero() {
        assert!(is_zero_u64(0));
        let one: u64 = 1;
        for shift in 0..u64::BITS {
            let value = one.wrapping_shl(shift);
            assert!(!is_zero_u64(value), "shift {shift}");
        }
        assert!(!is_zero_u64(u64::MAX));
    }
}
