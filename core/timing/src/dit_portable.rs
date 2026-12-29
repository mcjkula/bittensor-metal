//! The data-independent timing fallback where hardware DIT+SB is unavailable:
//! on non-`AArch64` targets, on `AArch64` builds without `+dit,+sb`, and under Miri.

#[cfg(not(miri))]
use core::arch::asm;

/// Emits a zero-instruction compiler barrier and returns that DIT was not set.
#[cfg(not(miri))]
pub(crate) fn enable() -> bool {
    // SAFETY: the block is empty: it emits no instruction and touches no register, stack or flag.
    // The memory clobber keeps secret accesses below the entry boundary.
    unsafe { asm!("", options(nostack, preserves_flags)) };
    false
}

/// Sets nothing, and returns that DIT was not set.
#[cfg(miri)]
pub(crate) const fn enable() -> bool {
    false
}

/// Emits a zero-instruction compiler barrier so preceding operations cannot
/// cross or tail-call past the drop.
#[cfg(not(miri))]
pub(crate) fn disable() {
    // SAFETY: the block is empty: it emits no instruction and touches no register, stack or flag.
    // The memory clobber keeps secret accesses and stack wipes above the exit boundary and
    // prevents sibling tail-call elimination of a preceding stack wipe.
    unsafe { asm!("", options(nostack, preserves_flags)) };
}

/// Clears nothing, since [`enable`] set nothing.
#[cfg(miri)]
pub(crate) const fn disable() {}

#[cfg(test)]
mod tests {
    use crate::DataIndependentTiming;

    #[test]
    fn enable_records_that_the_mode_was_not_set() {
        let timing = DataIndependentTiming::enable();
        assert!(!timing.was_enabled);
        drop(timing);
    }
}
