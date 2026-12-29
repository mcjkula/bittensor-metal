//! Shield ciphertext extents: a plaintext of up to the limit less the overhead takes the overhead
//! more, and a longer one is too long.

#![no_main]

use fuzz::Input;
use bittensor_shield::ciphertext::{self, MAX_CIPHERTEXT_BYTES, OVERHEAD_BYTES, SizeError};

/// The largest plaintext length drawn.
const LIMIT: u64 = 64 * 1024;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let length = usize::try_from(Input::new(input).value_in(0, LIMIT)).unwrap_or(usize::MAX);
    assert_eq!(ciphertext::encoded_len(0), Ok(OVERHEAD_BYTES));
    if length > MAX_CIPHERTEXT_BYTES - OVERHEAD_BYTES {
        assert_eq!(ciphertext::encoded_len(length), Err(SizeError::MessageTooLong));
    } else {
        assert_eq!(ciphertext::encoded_len(length), Ok(length + OVERHEAD_BYTES));
    }
});
