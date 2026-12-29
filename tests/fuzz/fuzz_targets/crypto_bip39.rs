//! BIP-39: entropy of 16, 20, 24, 28 or 32 bytes becomes a mnemonic that gives the entropy back.
//!
//! The input is the length choice and the entropy.

#![no_main]

use bittensor_crypto::bip39::{self, MAX_ENTROPY_BYTES, MAX_MNEMONIC_BYTES};
use fuzz::Input;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let length = 16 + 4 * input.value_in(0, 4) as usize;
    let entropy = input.array::<MAX_ENTROPY_BYTES>();
    let mut mnemonic = [0_u8; MAX_MNEMONIC_BYTES];
    let written =
        bip39::entropy_to_mnemonic(&entropy[..length], &mut mnemonic).expect("the length is valid");
    let mut decoded = [0_u8; MAX_ENTROPY_BYTES];
    let decoded_length =
        bip39::mnemonic_to_entropy(&mnemonic[..written], &mut decoded).expect("the mnemonic decodes");
    assert_eq!(&decoded[..decoded_length], &entropy[..length]);
});
