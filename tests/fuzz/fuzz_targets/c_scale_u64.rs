//! The C SCALE `u64` exports: every value encodes and decodes back through the C interface.

#![no_main]

use core::ptr::NonNull;

use bittensor_c::scale::{bt_scale_u64_decode, bt_scale_u64_encode};
use bittensor_c::status::Status;
use fuzz::Input;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let value = Input::new(input).value();
    let mut encoded = [0_u8; 8];
    let mut decoded = 0_u64;
    // SAFETY: the output is eight writable bytes that outlive the call.
    let status = unsafe { bt_scale_u64_encode(value, Some(NonNull::from(&mut encoded))) };
    assert_eq!(status, Status::Ok);
    // SAFETY: the input is eight readable bytes and the output a writable u64, both live.
    let status = unsafe {
        bt_scale_u64_decode(Some(NonNull::from(&mut encoded)), Some(NonNull::from(&mut decoded)))
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(decoded, value);
});
