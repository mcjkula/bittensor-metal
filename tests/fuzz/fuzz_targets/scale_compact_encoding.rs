//! SCALE compact `u64` encoding: every value encodes in `byte_len` bytes and decodes back whole,
//! and a two-byte encoding of a value below 64 is rejected as not minimal.

#![no_main]

use fuzz::Input;
use bittensor_scale::compact::{self, CompactError};

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let value = input.value();
    let mut encoded = [0_u8; compact::MAX_ENCODED_BYTES];
    let written = compact::encode_into(u128::from(value), &mut encoded).expect("a u64 fits");
    assert_eq!(written, compact::byte_len(u128::from(value)));
    assert_eq!(compact::decode::<u64>(&encoded[..written]), Ok((value, &[][..])));
    let small = input.value_in(0, 63) as u8;
    let malformed = [(small << 2) | 1, 0];
    assert_eq!(compact::decode::<u8>(&malformed), Err(CompactError::NonMinimal));
});
