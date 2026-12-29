//! SCALE fixed-width primitives and booleans over any input: totality, and a decoded value
//! encodes back to the bytes it was read from.

#![no_main]

use bittensor_scale::primitive::{self, Primitive, U128_BYTES, U256_BYTES};

/// Decodes one `T` from the front of `input` and checks that it encodes to the bytes it took.
fn check<T>(input: &[u8])
where
    T: Primitive,
{
    if let Ok((value, rest)) = primitive::decode::<T>(input) {
        let taken = input.len() - rest.len();
        let mut encoded = [0_u8; U256_BYTES];
        let written = primitive::encode_into(value, &mut encoded).expect("a primitive fits 32 bytes");
        assert_eq!(&encoded[..written], &input[..taken]);
    }
}

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    if let Ok((value, rest)) = primitive::decode_bool(input) {
        assert_eq!((input.len() - rest.len(), input[0]), (1, u8::from(value)));
    }
    check::<u8>(input);
    check::<i8>(input);
    check::<u16>(input);
    check::<i16>(input);
    check::<u32>(input);
    check::<i32>(input);
    check::<u64>(input);
    check::<i64>(input);
    check::<[u8; U128_BYTES]>(input);
    check::<[u8; U256_BYTES]>(input);
});
