//! JSON-RPC hex: bytes of at most 64 encode and decode back, and an odd number of digits is
//! rejected with the output as it was.

#![no_main]

use fuzz::Input;
use bittensor_rpc::json::hex::{self, DecodeError};

/// Bytes encoded at most.
const MAX_BYTES: usize = 64;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let bytes = Input::new(input).slice(MAX_BYTES);
    let mut encoded = [0_u8; 2 * MAX_BYTES];
    let written = hex::encode(bytes, &mut encoded).expect("the digits fit");
    let mut decoded = [0_u8; MAX_BYTES];
    let length = hex::decode(&encoded[..written], &mut decoded).expect("the digits decode");
    assert_eq!(&decoded[..length], bytes);
    let odd = [b'0'; 2 * MAX_BYTES + 1];
    decoded = [0xA5; MAX_BYTES];
    assert_eq!(hex::decode(&odd[..2 * bytes.len() + 1], &mut decoded), Err(DecodeError::Malformed));
    assert_eq!(decoded, [0xA5; MAX_BYTES]);
});
