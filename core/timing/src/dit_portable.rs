//! The data-independent timing fallback where hardware DIT+SB is unavailable:
//! on non-`AArch64` targets, on `AArch64` builds without `+dit,+sb`, under
//! Miri, and on WebAssembly.

/// Emits a zero-instruction compiler barrier and returns that DIT was not set.
pub(crate) fn enable() -> bool {
    cfg_select! {
        miri => false,
        target_family = "wasm" => {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            false
        }
        _ => {
            // SAFETY: the block is empty: it emits no instruction and touches no register, stack
            // or flag. The memory clobber keeps secret accesses below the entry boundary.
            unsafe { core::arch::asm!("", options(nostack, preserves_flags)) };
            false
        }
    }
}

/// Emits a zero-instruction compiler barrier so preceding operations cannot
/// cross or tail-call past the drop.
pub(crate) fn disable() {
    cfg_select! {
        miri => {}
        target_family = "wasm" => {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        }
        _ => {
            // SAFETY: the block is empty: it emits no instruction and touches no register, stack
            // or flag. The memory clobber keeps secret accesses and stack wipes above the exit
            // boundary and prevents sibling tail-call elimination of a preceding stack wipe.
            unsafe { core::arch::asm!("", options(nostack, preserves_flags)) };
        }
    }
}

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
