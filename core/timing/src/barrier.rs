//! The optimizer barrier as an empty assembly block.

use core::arch::asm;

#[cfg(not(target_pointer_width = "64"))]
mod narrow;
#[cfg(target_pointer_width = "64")]
mod wide;

/// Returns `value` through an empty assembly block that claims to change it.
pub(crate) fn opaque(value: u8) -> u8 {
    let mut word = usize::from(value);
    // SAFETY: the block is empty: it reads and writes the one register that holds `word` and
    // touches no memory, stack or flag. It hides the value from the optimizer, which then cannot
    // turn a mask built from it back into a branch, fold a comparison of it into an early exit, or
    // move its use past a later volatile instruction.
    unsafe { asm!("/* {0} */", inout(reg) word, options(nomem, nostack, preserves_flags)) };
    let [low, ..] = word.to_le_bytes();
    low
}

/// Returns `value` through the barrier, in the registers of the target's width.
pub(crate) fn opaque_u32(value: u32) -> u32 {
    cfg_select! {
        target_pointer_width = "64" => wide::opaque_u32(value),
        _ => narrow::opaque_u32(value),
    }
}

/// Returns `value` through the barrier, in the registers of the target's width.
pub(crate) fn opaque_u64(value: u64) -> u64 {
    cfg_select! {
        target_pointer_width = "64" => wide::opaque_u64(value),
        _ => narrow::opaque_u64(value),
    }
}
