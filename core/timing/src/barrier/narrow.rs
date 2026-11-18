//! The barrier for 32- and 64-bit words on a target whose registers hold 32 bits.

use core::arch::asm;

/// Returns `word` through an empty assembly block that claims to change its register.
pub(crate) fn opaque_u32(mut word: u32) -> u32 {
    // SAFETY: the block is empty: it reads and writes the one register that holds `word` and
    // touches no memory, stack or flag. The optimizer must treat the result as unknown.
    unsafe { asm!("/* {0} */", inout(reg) word, options(nomem, nostack, preserves_flags)) };
    word
}

/// Returns `value` with each 32-bit half through its own register.
pub(crate) fn opaque_u64(value: u64) -> u64 {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = value.to_le_bytes();
    let [l0, l1, l2, l3] = opaque_u32(u32::from_le_bytes([b0, b1, b2, b3])).to_le_bytes();
    let [h0, h1, h2, h3] = opaque_u32(u32::from_le_bytes([b4, b5, b6, b7])).to_le_bytes();
    u64::from_le_bytes([l0, l1, l2, l3, h0, h1, h2, h3])
}
