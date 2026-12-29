//! Generated static library link root.

#![no_std]

use core::panic::PanicInfo;

use bittensor_c::panic;
use bittensor_node_subtensor_c as _;

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    panic::path_survived()
}
