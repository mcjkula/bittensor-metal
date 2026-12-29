//! SCALE compact integers of every width over any input: totality, and a decoded value encodes
//! back to the bytes it was read from (canonical form).

#![no_main]

use bittensor_scale::compact;

/// Decodes one compact `T` from the front of `input` and checks that it encodes to the bytes it
/// took.
fn check<T>(input: &[u8])
where
    T: TryFrom<u64> + TryFrom<u128> + Into<u128>,
{
    if let Ok((value, rest)) = compact::decode::<T>(input) {
        let taken = input.len() - rest.len();
        let mut encoded = [0_u8; compact::MAX_ENCODED_BYTES];
        let written = compact::encode_into(value.into(), &mut encoded).expect("a compact fits");
        assert_eq!(&encoded[..written], &input[..taken]);
    }
}

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    check::<u8>(input);
    check::<u16>(input);
    check::<u32>(input);
    check::<u64>(input);
    check::<u128>(input);
});
