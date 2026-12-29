//! SEC1 secp256k1 points over any input: totality of the compressed and uncompressed decodings,
//! and a decoded point encodes back to its input.
//!
//! The input is 33 bytes of a compressed encoding, then 65 of an uncompressed one.

#![no_main]

use bittensor_crypto::secp256k1::group::{COMPRESSED_BYTES, Point, UNCOMPRESSED_BYTES};
use fuzz::Input;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let compressed = input.array::<COMPRESSED_BYTES>();
    let uncompressed = input.array::<UNCOMPRESSED_BYTES>();
    if let Ok(point) = Point::decode_compressed(&compressed) {
        let affine = point.to_affine().expect("a decoded point is finite");
        assert_eq!(affine.to_compressed(), compressed);
    }
    if let Ok(point) = Point::decode_uncompressed(&uncompressed) {
        let affine = point.to_affine().expect("a decoded point is finite");
        assert_eq!(affine.to_uncompressed(), uncompressed);
    }
});
