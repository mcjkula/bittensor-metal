//! Secret URIs over any input: totality of the sr25519 keypair and the ed25519 seed derivations,
//! and a failure leaves the output zero.

#![no_main]

use bittensor_crypto::ed25519::Seed;
use bittensor_crypto::sr25519::Keypair;
use bittensor_crypto::suri;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut keypair = Keypair::ZERO;
    if suri::keypair_from_uri(input, &mut keypair).is_err() {
        assert_eq!(keypair.expose_secret(), Keypair::ZERO.expose_secret());
    }
    let mut seed = Seed::ZERO;
    let _: Result<_, _> = suri::seed_from_uri(input, &mut seed);
});
