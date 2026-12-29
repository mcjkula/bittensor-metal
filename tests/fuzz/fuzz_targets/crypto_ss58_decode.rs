//! SS58 addresses over any input: totality, and a decoded address encodes back to an address
//! that decodes to the same account and prefix.

#![no_main]

use bittensor_crypto::ss58::{self, MAX_ADDRESS_BYTES};

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let Ok(decoded) = ss58::decode(input) else { return };
    let mut address = [0_u8; MAX_ADDRESS_BYTES];
    let written = ss58::encode(&decoded.account_id, decoded.prefix, &mut address)
        .expect("a decoded prefix encodes");
    assert_eq!(ss58::decode(&address[..written]), Ok(decoded));
});
