//! Helpers for the tests of other crates, which name this package under
//! `[dev-dependencies]`.
//!
//! [`check_every_failure`] runs a function once for each allocation it
//! makes, with that allocation refused: Zig's
//! `std.testing.checkAllAllocationFailures`. [`SplitMix64`] draws inputs
//! from a seed written in the test, so a test of generated inputs sees the
//! same inputs on every run.

#![no_std]
#![forbid(unsafe_code)]

use core::alloc::Allocator;
use core::error::Error;
use core::{fmt, mem};

use allocators::Failing;

/// Added to the state of [`SplitMix64`] before each draw: the fraction of
/// the golden ratio in 64 bits.
const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Multiplier of the first step of the mix.
const MIX_FIRST: u64 = 0xBF58_476D_1CE4_E5B9;

/// Multiplier of the second step of the mix.
const MIX_SECOND: u64 = 0x94D0_49BB_1331_11EB;

/// Shift of the first step of the mix.
const SHIFT_FIRST: u32 = 30;

/// Shift of the second step of the mix.
const SHIFT_SECOND: u32 = 27;

/// Shift of the last step of the mix.
const SHIFT_LAST: u32 = 31;

/// Reasons [`check_every_failure`] rejects a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCheckError {
    /// The function succeeded although a request was refused: it swallowed
    /// the refusal, or reached a fallback that hides it.
    MissingFailure {
        /// Number of the refused request, counted from zero.
        index: usize,
    },
    /// The function failed although every request was granted.
    UnexpectedFailure,
    /// Bytes stayed allocated after a run and its result were dropped.
    UnexpectedLeak {
        /// Bytes still allocated.
        bytes: usize,
        /// Number of the refused request, counted from zero. It equals the
        /// number of requests for the run that refused none.
        index: usize,
    },
    /// The function returned an error other than its out-of-memory error.
    VariantMismatch {
        /// Number of the refused request, counted from zero.
        index: usize,
    },
}

impl fmt::Display for FailureCheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingFailure { index } => {
                write!(f, "function succeeded with request {index} refused")
            }
            Self::UnexpectedFailure => f.write_str("function failed with every request granted"),
            Self::UnexpectedLeak { bytes, index } => {
                write!(
                    f,
                    "{bytes} bytes stayed allocated after the run that refused request {index}"
                )
            }
            Self::VariantMismatch { index } => {
                write!(
                    f,
                    "function returned another error than out of memory with request {index} refused"
                )
            }
        }
    }
}

impl Error for FailureCheckError {}

/// Numbers drawn from a seed by the `SplitMix64` generator.
///
/// The whole state is one `u64`, so the seed written in a test fixes every
/// input the test draws, on every run and on every machine.
#[derive(Debug, Clone)]
pub struct SplitMix64 {
    /// The seed, advanced by `GOLDEN_GAMMA` at each draw, wrapping.
    state: u64,
}

impl SplitMix64 {
    /// A generator whose sequence `seed` fixes.
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Returns an element of `items` chosen by the next number, or `None` if
    /// `items` is empty.
    pub fn choose<'items, T>(&mut self, items: &'items [T]) -> Option<&'items T> {
        let len = u64::try_from(items.len()).ok()?;
        let index = usize::try_from(self.draw().checked_rem(len)?).ok()?;
        items.get(index)
    }

    /// Returns the next number of the sequence.
    pub const fn draw(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN_GAMMA);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> SHIFT_FIRST)).wrapping_mul(MIX_FIRST);
        mixed = (mixed ^ (mixed >> SHIFT_SECOND)).wrapping_mul(MIX_SECOND);
        mixed ^ (mixed >> SHIFT_LAST)
    }
}

/// What became of one run of the function, whose result is already dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// The function returned an error other than out of memory.
    OtherError,
    /// The function returned its out-of-memory error.
    OutOfMemory,
    /// The function succeeded.
    Succeeded,
}

/// Runs `body` once with every request granted, to count its requests, and
/// then once for each request, with that request and every later one
/// refused.
///
/// Returns the number of requests the first run made. Each run must leave
/// no byte allocated once its result is dropped, and each run that meets a
/// refusal must return an error of the variant of `out_of_memory`, which
/// is an enum. The value that `body` returns cannot borrow the allocator, so a
/// test returns a summary of it, such as a length.
///
/// An allocation that aborts when it fails, such as the growth of a `push`
/// without a reservation, ends the test process when its request is
/// refused, so this check also finds the allocations that are not fallible.
///
/// # Errors
///
/// The first requirement that a run broke:
///
/// - [`FailureCheckError::UnexpectedFailure`] if `body` fails with every
///   request granted.
/// - [`FailureCheckError::UnexpectedLeak`] if bytes stay allocated after a
///   run.
/// - [`FailureCheckError::VariantMismatch`] if a refusal makes `body` return
///   another error.
/// - [`FailureCheckError::MissingFailure`] if `body` succeeds although a
///   request was refused.
pub fn check_every_failure<T, E, F: FnMut(&(dyn Allocator + Sync)) -> Result<T, E>>(
    base: &(dyn Allocator + Sync),
    mut body: F,
    out_of_memory: &E,
) -> Result<usize, FailureCheckError> {
    let granted = Failing::new(base, usize::MAX);
    let first = outcome(body(&granted), out_of_memory);
    let requests = granted.requests();
    if first != Outcome::Succeeded {
        return Err(FailureCheckError::UnexpectedFailure);
    }
    if granted.live() != 0 {
        return Err(FailureCheckError::UnexpectedLeak { bytes: granted.live(), index: requests });
    }
    for index in 0..requests {
        let failing = Failing::new(base, index);
        let found = outcome(body(&failing), out_of_memory);
        if failing.live() != 0 {
            return Err(FailureCheckError::UnexpectedLeak { bytes: failing.live(), index });
        }
        match found {
            Outcome::OtherError => return Err(FailureCheckError::VariantMismatch { index }),
            Outcome::OutOfMemory => {}
            Outcome::Succeeded => return Err(FailureCheckError::MissingFailure { index }),
        }
    }
    Ok(requests)
}

/// Classifies `result`, and drops it.
fn outcome<T, E>(result: Result<T, E>, out_of_memory: &E) -> Outcome {
    match result {
        Ok(_) => Outcome::Succeeded,
        Err(failure) => {
            if mem::discriminant(&failure) == mem::discriminant(out_of_memory) {
                Outcome::OutOfMemory
            } else {
                Outcome::OtherError
            }
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::alloc::Global;
    use alloc::format;
    use alloc::vec::Vec;
    use core::alloc::Layout;

    use super::*;

    /// Texts that [`concat`] joins, with one request for each.
    const TEXTS: [&[u8]; 3] = [b"one", b"two", b"three"];

    /// Reasons [`concat`] fails.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum ConcatError {
        /// A text is empty.
        MissingText,
        /// The allocator refused a request.
        OutOfMemory,
    }

    /// Joins `texts` in memory from `allocator`, reserving for each text in turn.
    fn concat<'allocator>(
        texts: &[&[u8]],
        allocator: &'allocator dyn Allocator,
    ) -> Result<Vec<u8, &'allocator dyn Allocator>, ConcatError> {
        let mut joined = Vec::new_in(allocator);
        for text in texts {
            if text.is_empty() {
                return Err(ConcatError::MissingText);
            }
            let Ok(()) = joined.try_reserve_exact(text.len()) else {
                return Err(ConcatError::OutOfMemory);
            };
            joined.extend_from_slice(text);
        }
        Ok(joined)
    }

    /// Joins [`TEXTS`] and returns the length, or zero if memory runs out.
    fn swallow_refusal(allocator: &(dyn Allocator + Sync)) -> usize {
        concat(&TEXTS, allocator).map(|joined| joined.len()).unwrap_or(0)
    }

    /// Allocates a word from `allocator` and never frees it.
    fn leak_word(allocator: &(dyn Allocator + Sync)) -> Result<usize, ConcatError> {
        let Ok(block) = allocator.allocate(Layout::new::<u64>()) else {
            return Err(ConcatError::OutOfMemory);
        };
        Ok(block.len())
    }

    /// Joins [`TEXTS`] and reports a refusal as a missing text.
    fn rename_refusal(allocator: &(dyn Allocator + Sync)) -> Result<usize, ConcatError> {
        let joined = concat(&TEXTS, allocator).map_err(|_failure| ConcatError::MissingText)?;
        Ok(joined.len())
    }

    #[test]
    fn check_every_failure_counts_the_requests_of_a_function_that_fails_cleanly() {
        let checked = check_every_failure(
            &Global,
            |allocator| concat(&TEXTS, allocator).map(|joined| joined.len()),
            &ConcatError::OutOfMemory,
        );
        assert_eq!(checked, Ok(3));
    }

    #[test]
    fn check_every_failure_reports_a_function_that_swallows_a_refusal() {
        let checked = check_every_failure(
            &Global,
            |allocator| Ok::<usize, ConcatError>(swallow_refusal(allocator)),
            &ConcatError::OutOfMemory,
        );
        assert_eq!(checked, Err(FailureCheckError::MissingFailure { index: 0 }));
    }

    #[test]
    fn check_every_failure_reports_a_function_that_fails_without_a_refusal() {
        let checked = check_every_failure(
            &Global,
            |allocator| concat(&[b"one", b""], allocator).map(|joined| joined.len()),
            &ConcatError::OutOfMemory,
        );
        assert_eq!(checked, Err(FailureCheckError::UnexpectedFailure));
    }

    #[test]
    fn check_every_failure_reports_the_bytes_a_function_leaks() {
        let checked = check_every_failure(&Global, leak_word, &ConcatError::OutOfMemory);
        assert_eq!(checked, Err(FailureCheckError::UnexpectedLeak { bytes: 8, index: 1 }));
    }

    #[test]
    fn check_every_failure_reports_a_function_that_returns_another_error() {
        let checked = check_every_failure(&Global, rename_refusal, &ConcatError::OutOfMemory);
        assert_eq!(checked, Err(FailureCheckError::VariantMismatch { index: 0 }));
    }

    #[test]
    fn fmt_names_the_refused_request_of_a_leak() {
        let failure = FailureCheckError::UnexpectedLeak { bytes: 12, index: 3 };
        assert_eq!(
            format!("{failure}"),
            "12 bytes stayed allocated after the run that refused request 3"
        );
    }

    #[test]
    fn draw_returns_the_published_sequence_of_seed_zero() {
        let mut generator = SplitMix64::new(0);
        let drawn = [generator.draw(), generator.draw(), generator.draw()];
        assert_eq!(drawn, [0xE220_A839_7B1D_CDAF, 0x6E78_9E6A_A1B9_65F4, 0x06C4_5D18_8009_454F]);
    }

    #[test]
    fn choose_returns_none_from_no_items() {
        let mut generator = SplitMix64::new(7);
        assert_eq!(generator.choose::<u8>(&[]), None);
    }

    #[test]
    fn choose_reaches_every_item() {
        let mut generator = SplitMix64::new(7);
        let mut seen = [false; 4];
        for _ in 0_u8..64 {
            let &index = generator.choose(&[0_usize, 1, 2, 3]).unwrap();
            seen[index] = true;
        }
        assert_eq!(seen, [true; 4]);
    }
}
