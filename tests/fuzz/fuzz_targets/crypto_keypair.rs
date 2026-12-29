//! Encoded keypairs over any input: totality of the sr25519 admission, which wipes the keypair on
//! failure, and of the secp256k1 private key decoding; and the encoding of the keypair a
//! mini-secret expands to is admitted.
//!
//! The input is the 96-byte sr25519 encoding, whose first 32 bytes are also the secp256k1 key,
//! then the 32-byte mini-secret.

#![no_main]

use bittensor_crypto::secp256k1::scalar::Scalar;
use bittensor_crypto::sr25519::{KEYPAIR_BYTES, Keypair, MINI_SECRET_BYTES};
use fuzz::Input;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let encoded = input.array::<KEYPAIR_BYTES>();
    let mut keypair = Keypair::ZERO;
    if keypair.admit(&encoded).is_err() {
        assert_eq!(keypair.expose_secret(), Keypair::ZERO.expose_secret());
    }
    let private_key: [u8; 32] = encoded[..32].try_into().expect("32 of 96 bytes");
    let _: Result<_, _> = Scalar::decode_private_key(&private_key);
    let mini_secret = input.array::<MINI_SECRET_BYTES>();
    let mut expanded = [0_u8; KEYPAIR_BYTES];
    Keypair::expand_into(&mini_secret, &mut expanded);
    let mut admitted = Keypair::ZERO;
    assert_eq!(admitted.admit(&expanded), Ok(()));
});
