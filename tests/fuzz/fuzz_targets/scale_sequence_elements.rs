//! SCALE sequences of fixed-width elements, booleans and characters over any input: totality,
//! and a decoded sequence encodes back to the bytes it was read from.

#![no_main]

use bittensor_scale::primitive::Primitive;
use bittensor_scale::sequence::{self, Elements};

/// Checks that `elements`, decoded from the front of `input` with `rest` behind it, encode to
/// the bytes they took.
fn encodes_back<T>(input: &[u8], elements: Elements<'_, T>, rest: &[u8])
where
    T: Primitive,
{
    let taken = &input[..input.len() - rest.len()];
    let mut encoded = vec![0_u8; taken.len()];
    let written = sequence::encode_wires_into::<T>(elements.wires(), &mut encoded)
        .expect("the sequence fits");
    assert_eq!(&encoded[..written], taken);
}

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    if let Ok((elements, rest)) = sequence::decode::<u16>(input) {
        encodes_back(input, elements, rest);
    }
    if let Ok((elements, rest)) = sequence::decode::<u64>(input) {
        encodes_back(input, elements, rest);
    }
    if let Ok((elements, rest)) = sequence::decode_bools(input) {
        let taken = &input[..input.len() - rest.len()];
        let mut encoded = vec![0_u8; taken.len()];
        let written =
            sequence::encode_bytes_into(elements.as_bytes(), &mut encoded).expect("fits");
        assert_eq!(&encoded[..written], taken);
        assert!(elements.as_bytes().iter().zip(elements.clone()).all(|(&b, v)| (b == 1) == v));
    }
    if let Ok((elements, rest)) = sequence::decode_chars(input) {
        let taken = &input[..input.len() - rest.len()];
        let mut encoded = vec![0_u8; taken.len()];
        let written =
            sequence::encode_wires_into::<u32>(elements.wires(), &mut encoded).expect("fits");
        assert_eq!(&encoded[..written], taken);
        assert_eq!(elements.clone().count(), elements.len());
    }
});
