//! SS58: an account under any prefix up to 16,383 encodes and decodes back, the reserved prefixes
//! 46 and 47 are rejected, and an address whose last character is changed is rejected for one
//! of the changes.
//!
//! The input is the 32-byte account and the prefix.

#![no_main]

use bittensor_crypto::ss58::{self, DecodeError, Decoded, EncodeError, MAX_ADDRESS_BYTES};
use fuzz::Input;

/// The characters of an address.
const ALPHABET: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let account_id = input.array::<32>();
    let prefix = input.value_in(0, 16_383) as u16;
    let mut address = [0_u8; MAX_ADDRESS_BYTES];
    if prefix == 46 || prefix == 47 {
        assert_eq!(ss58::encode(&account_id, prefix, &mut address), Err(EncodeError::InvalidPrefix));
        return;
    }
    let written = ss58::encode(&account_id, prefix, &mut address).expect("the prefix encodes");
    assert_eq!(ss58::decode(&address[..written]), Ok(Decoded { account_id, prefix }));
    let original = address[written - 1];
    let rejected = ALPHABET.iter().filter(|&&replacement| replacement != original).any(|&replacement| {
        address[written - 1] = replacement;
        ss58::decode(&address[..written]) == Err(DecodeError::InvalidAddress)
    });
    assert!(rejected, "no change of the last character is rejected");
});
