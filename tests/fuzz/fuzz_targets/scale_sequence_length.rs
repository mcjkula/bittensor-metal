//! SCALE sequence lengths over any input: totality, and a length is a canonical compact `u32`.

#![no_main]

use bittensor_scale::{compact, sequence};

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let decoded = sequence::decode_length(input);
    let narrowed = compact::decode::<u32>(input);
    assert_eq!(decoded.map(|(length, rest)| (length as u64, rest)), narrowed.map(|(length, rest)| (u64::from(length), rest)));
});
