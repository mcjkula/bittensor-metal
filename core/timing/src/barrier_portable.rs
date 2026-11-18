//! The optimizer barrier for Miri, which runs no assembly.

use core::ptr;

/// Returns `value` after a volatile write and read of a local, which Miri
/// executes.
pub(crate) fn opaque(value: u8) -> u8 {
    let mut slot: u8 = 0;
    // SAFETY: `slot` is a local, aligned and exclusively borrowed for the write. The volatile
    // write cannot be removed, so the optimizer cannot carry `value` past it.
    unsafe { ptr::write_volatile(&raw mut slot, value) };
    // SAFETY: `slot` is a local, aligned and initialized by the write above. The volatile read
    // returns a value the optimizer cannot know, so it cannot turn a mask built from it back
    // into a branch.
    unsafe { ptr::read_volatile(&raw const slot) }
}

/// Returns `value` after a volatile write and read of a local, which Miri executes.
pub(crate) fn opaque_u32(value: u32) -> u32 {
    let mut slot: u32 = 0;
    // SAFETY: `slot` is a local, aligned and exclusively borrowed for the write.
    unsafe { ptr::write_volatile(&raw mut slot, value) };
    // SAFETY: `slot` is a local, aligned and initialized by the write above.
    unsafe { ptr::read_volatile(&raw const slot) }
}

/// Returns `value` after a volatile write and read of a local, which Miri executes.
pub(crate) fn opaque_u64(value: u64) -> u64 {
    let mut slot: u64 = 0;
    // SAFETY: `slot` is a local, aligned and exclusively borrowed for the write.
    unsafe { ptr::write_volatile(&raw mut slot, value) };
    // SAFETY: `slot` is a local, aligned and initialized by the write above.
    unsafe { ptr::read_volatile(&raw const slot) }
}
