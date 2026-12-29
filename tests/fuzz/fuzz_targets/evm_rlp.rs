//! RLP items over any input: totality, and an input decodes as one item exactly when its first
//! item takes all of it.

#![no_main]

use bittensor_evm::rlp;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let whole = rlp::decode(input);
    let first = rlp::decode_item(input);
    match first {
        Ok((item, rest)) if rest.is_empty() => assert_eq!(whole, Ok(item)),
        Ok(_) | Err(_) => assert!(whole.is_err()),
    }
});
