//! JSON-RPC hex text over any input: totality, a failure leaves the output as it was, and
//! decoded bytes encode back to the digits, up to their case.

#![no_main]

use bittensor_rpc::json::hex;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut decoded = vec![0xA5_u8; input.len()];
    match hex::decode(input, &mut decoded) {
        Ok(length) => {
            let mut encoded = vec![0_u8; 2 * length];
            let written = hex::encode(&decoded[..length], &mut encoded).expect("the digits fit");
            assert!(encoded[..written].eq_ignore_ascii_case(hex::digits(input)));
        }
        Err(_) => assert!(decoded.iter().all(|&byte| byte == 0xA5)),
    }
});
