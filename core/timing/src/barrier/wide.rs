//! The barrier for 32- and 64-bit words on a target whose registers hold 64 bits.

use core::arch::asm;

/// Returns `value` through one 64-bit register, whose low half is the result.
pub(crate) fn opaque_u32(value: u32) -> u32 {
    let [b0, b1, b2, b3, ..] = opaque_u64(u64::from(value)).to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// Returns `word` through an empty assembly block that claims to change its register.
pub(crate) fn opaque_u64(mut word: u64) -> u64 {
    // SAFETY: the block is empty: it reads and writes the one register that holds `word` and
    // touches no memory, stack or flag. The optimizer must treat the result as unknown.
    unsafe { asm!("/* {0} */", inout(reg) word, options(nomem, nostack, preserves_flags)) };
    word
}
