//! Eras over any input: totality, and a decoded era encodes back to the bytes it was read from.

#![no_main]

use runtime::extrinsic::era::{self, Era};

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    match era::decode(input) {
        Ok((Era::Immortal, taken)) => assert_eq!((taken, input[0]), (1, 0)),
        Ok((Era::Mortal(mortal), taken)) => {
            assert_eq!(taken, 2);
            assert_eq!(mortal.encoded().to_le_bytes(), [input[0], input[1]]);
        }
        Err(_) => {}
    }
});
