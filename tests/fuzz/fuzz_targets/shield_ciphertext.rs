//! Shield ciphertexts over any input, unshielded under the sequential ML-KEM-768 key: totality,
//! and an opened plaintext is the input less the envelope.

#![no_main]

use std::sync::LazyLock;

use fuzz::Input;
use bittensor_shield::ciphertext::{self, OVERHEAD_BYTES, Scratch};
use bittensor_shield::kem::DECAPSULATION_KEY_BYTES;
use vectors::foreign::ML_KEM768;

/// The longest input read.
const MAX_INPUT: usize = 16 * 1024;

/// The decapsulation key of the sequential vector.
static KEY: LazyLock<[u8; DECAPSULATION_KEY_BYTES]> =
    LazyLock::new(|| fuzz::array(&fuzz::row(ML_KEM768, Some("sequential")), "dk"));

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let encoded = Input::new(input).slice(MAX_INPUT);
    let mut scratch = Scratch::EMPTY;
    let mut output = [0_u8; MAX_INPUT];
    if let Ok(len) = ciphertext::unshield(&KEY, encoded, &mut scratch, &mut output) {
        assert_eq!(len + OVERHEAD_BYTES, encoded.len());
    }
});
