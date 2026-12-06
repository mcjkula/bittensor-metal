//! The root of the constant-time firmware static library.

#![no_std]
#![forbid(unsafe_code)]

use core::panic::PanicInfo;

/// Ends every panic path in a call that fails the link.
#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    constant_time_c::path_survived()
}
