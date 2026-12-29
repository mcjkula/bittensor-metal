//! SCALE byte sequences and strings over any input: totality, and a decoded sequence encodes back
//! to the bytes it was read from.

#![no_main]

use bittensor_scale::sequence;

/// Checks that `bytes`, decoded from the front of `input` with `rest` behind it, encodes to the
/// bytes it took.
fn encodes_back(input: &[u8], bytes: &[u8], rest: &[u8]) {
    let taken = &input[..input.len() - rest.len()];
    let mut encoded = vec![0_u8; taken.len()];
    let written = sequence::encode_bytes_into(bytes, &mut encoded).expect("the sequence fits");
    assert_eq!(&encoded[..written], taken);
}

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    if let Ok((bytes, rest)) = sequence::decode_bytes(input) {
        encodes_back(input, bytes, rest);
    }
    if let Ok((text, rest)) = sequence::decode_str(input) {
        encodes_back(input, text.as_bytes(), rest);
    }
});
