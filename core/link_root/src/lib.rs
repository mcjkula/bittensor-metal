//! The root of the Bittensor Metal static library.

#![no_std]
#![forbid(unsafe_code)]

use core::panic::PanicInfo;

use bittensor_c::panic;

/// Ends every panic path in a call that fails the link.
#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    panic::path_survived()
}
