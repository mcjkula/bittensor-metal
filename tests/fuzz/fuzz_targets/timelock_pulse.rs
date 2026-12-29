//! Quicknet pulses over any public key, signature, round and randomness: totality of the
//! verification, which decodes the G2 key and the G1 signature.
//!
//! The input is the 96-byte key, the 48-byte signature, the round and the 32-byte randomness.

#![no_main]

use fuzz::Input;
use bittensor_timelock::bls12_381::pairing::SecretScratch;
use bittensor_timelock::quicknet;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let public_key = input.array::<96>();
    let signature = input.array::<48>();
    let round = input.value();
    let randomness = input.array::<32>();
    let mut scratch = SecretScratch::ZERO;
    let _: Result<_, _> = quicknet::verify(&public_key, &signature, round, &randomness, &mut scratch);
});
