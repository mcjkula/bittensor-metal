//! Ed25519 and sr25519 signatures over any public key, signature and message: totality of the
//! verifications, which decode the key and the signature.
//!
//! The input is the 32-byte public key, the 64-byte signature, and the message.

#![no_main]

use bittensor_crypto::sr25519::SignInput;
use bittensor_crypto::{ed25519, sr25519};
use fuzz::Input;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let key = input.array::<32>();
    let signature = input.array::<64>();
    let message = input.rest();
    let _: Result<_, _> = ed25519::verify(
        &ed25519::Signature { bytes: signature },
        &ed25519::PublicKey { bytes: key },
        message,
    );
    let _: Result<_, _> = sr25519::verify(
        &sr25519::Signature { bytes: signature },
        &sr25519::PublicKey { bytes: key },
        &SignInput { context: b"substrate", message },
    );
});
