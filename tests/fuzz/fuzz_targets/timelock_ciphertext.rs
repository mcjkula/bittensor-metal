//! Timelock ciphertexts over any input, decrypted with the valid quicknet pulse of round 1000:
//! totality, and a failure leaves the output as it was.

#![no_main]

use std::sync::LazyLock;

use bittensor_timelock::ibe::{self, DecryptScratch};
use vectors::foreign::QUICKNET_VERIFY;

/// The round of the pulse.
const ROUND: u64 = 1000;

/// Bytes of the output.
const OUTPUT_BYTES: usize = 256;

/// The public key, signature and randomness of the valid pulse.
static PULSE: LazyLock<([u8; 96], [u8; 48], [u8; 32])> = LazyLock::new(|| {
    let row = fuzz::row(QUICKNET_VERIFY, Some("valid_round_1000"));
    (fuzz::array(&row, "public_key"), fuzz::array(&row, "signature"), fuzz::array(&row, "randomness"))
});

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let (public_key, signature, randomness) = &*PULSE;
    let mut scratch = DecryptScratch::ZERO;
    let mut output = [0xA5_u8; OUTPUT_BYTES];
    let decrypted =
        ibe::decrypt(public_key, signature, ROUND, randomness, input, &mut scratch, &mut output);
    if decrypted.is_err() {
        assert_eq!(output, [0xA5_u8; OUTPUT_BYTES]);
    }
});
