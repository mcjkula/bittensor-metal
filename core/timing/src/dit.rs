//! The data-independent timing mode of `AArch64`, and the speculation barrier
//! that follows the switch into it.

use core::arch::asm;

/// The bit of the DIT register, as `mrs` reads it, that is set while the
/// mode holds.
const DIT_BIT: u64 = 1 << 24;

const _: () = assert!(
    cfg!(target_feature = "dit") && cfg!(target_feature = "sb"),
    "secret operations on AArch64 run on a processor with DIT and SB: select a compatible CPU \
     or enable +dit,+sb",
);

/// Sets DIT and issues SB unless DIT is set already, and returns whether
/// DIT was set before.
pub(crate) fn enable() -> bool {
    let previous: u64;
    // SAFETY: `mrs` copies the DIT register into one general register and writes nothing else.
    // The block keeps its memory clobber, so no access to a secret moves above the read of the
    // mode that protects it.
    unsafe { asm!("mrs {0}, DIT", out(reg) previous, options(nostack, preserves_flags)) };
    let was_enabled = (previous & DIT_BIT) != 0;
    if !was_enabled {
        // SAFETY: setting DIT changes only the timing of later data-processing instructions,
        // which no longer depends on their operands; no register, flag or memory the program
        // reads changes. The memory clobber keeps every access to a secret below the switch.
        unsafe { asm!("msr DIT, #1", options(nostack, preserves_flags)) };
        // SAFETY: `sb` only stops later instructions from running speculatively until it completes,
        // so none of them runs before the mode holds. The memory clobber keeps every access to a
        // secret below the barrier.
        unsafe { asm!("sb", options(nostack, preserves_flags)) };
    }
    was_enabled
}

/// Clears DIT.
pub(crate) fn disable() {
    // SAFETY: clearing DIT changes only the timing of later instructions; no register, flag or
    // memory the program reads changes. The memory clobber keeps every access to a secret above
    // the switch.
    unsafe { asm!("msr DIT, #0", options(nostack, preserves_flags)) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DataIndependentTiming;

    /// Returns the DIT register.
    fn read() -> u64 {
        let value: u64;
        // SAFETY: `mrs` copies the DIT register into one general register and writes nothing
        // else.
        unsafe { asm!("mrs {0}, DIT", out(reg) value, options(nostack, preserves_flags)) };
        value
    }

    /// Writes `value` to the DIT register.
    fn write(value: u64) {
        // SAFETY: writing DIT changes only the timing of later instructions of this thread.
        unsafe { asm!("msr DIT, {0}", in(reg) value, options(nostack, preserves_flags)) };
    }

    #[test]
    fn enable_preserves_the_caller_and_nested_processor_state() {
        let original = read();
        for initial in [0, DIT_BIT] {
            write(initial);
            let outer = DataIndependentTiming::enable();
            assert_eq!(outer.was_enabled, initial == DIT_BIT, "initial {initial:#x}");
            let inner = DataIndependentTiming::enable();
            assert!(inner.was_enabled, "initial {initial:#x}");
            drop(inner);
            assert_eq!(read(), DIT_BIT, "initial {initial:#x}");
            drop(outer);
            assert_eq!(read(), initial, "initial {initial:#x}");
        }
        write(original);
    }
}
